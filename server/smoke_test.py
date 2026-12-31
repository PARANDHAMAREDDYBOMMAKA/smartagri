import http.server, json, os, re, subprocess, sys, threading, time, urllib.error, urllib.parse, urllib.request

PORT = os.environ.get("SMOKE_PORT", "8099")
BASE = f"http://localhost:{PORT}/api"
WEB = "http://localhost:8081"
if "neon.tech" in os.environ["DATABASE_URL"]:
    sys.exit("Refusing to run against Neon. Use a throwaway database.")

blank = ["UPSTASH_REDIS_REST_URL", "UPSTASH_REDIS_REST_TOKEN", "QSTASH_TOKEN", "BREVO_API_KEY", "EMAIL_FROM", "APP_ENV", "WEB_ORIGIN"]
env = {**os.environ, **{k: "" for k in blank}, "PORT": PORT}
asked = []
CROP = {
    "is_crop": True, "name": "Jowar", "telugu_name": "జొన్న", "days_to_harvest": 105,
    "steps": [
        {"start_day": a, "end_day": b, "kind": kind, "title": "Do this", "how": "Turn the soil over and break the big clods by hand."}
        for a, b, kind in [(-14, -1, "plough"), (0, 1, "sow"), (15, 34, "weed"), (35, 60, "water"), (100, 112, "harvest")]
    ],
}
VILLAGES = """
INSERT INTO villages (id, name, telugu, kind, mandal, district, state, latitude, longitude)
SELECT * FROM (VALUES
    (1, 'Nadimicherla', 'నడిమిచెర్ల', 'village', 'Kalakada', 'Annamayya', 'Andhra Pradesh', 13.832, 78.684),
    (2, 'Nancherla', NULL, 'village', 'Chippagiri', 'Kurnool', 'Andhra Pradesh', 15.1, 77.4)
) AS v WHERE NOT EXISTS (SELECT 1 FROM villages)
"""


def fake_forecast():
    days = [time.strftime("%Y-%m-%d", time.gmtime(time.time() + 19800 + 86400 * d)) for d in range(5)]
    hours = [f"{d}T{h:02}:00" for d in days for h in range(24)]
    now = {"time": f"{days[0]}T09:00", "is_day": 1, "weather_code": 1, "temperature_2m": 27.5, "apparent_temperature": 28, "relative_humidity_2m": 60, "precipitation": 0, "wind_speed_10m": 8, "wind_gusts_10m": 15}
    hourly = {"time": hours, **{k: [v] * len(hours) for k, v in {"temperature_2m": 26, "weather_code": 1, "is_day": 1, "precipitation_probability": 5, "wind_speed_10m": 8}.items()}}
    daily = {"time": days, **{k: [v] * 5 for k, v in {"weather_code": 1, "temperature_2m_max": 30, "temperature_2m_min": 19, "precipitation_sum": 0, "precipitation_probability_max": 5, "wind_gusts_10m_max": 20}.items()}}
    return {"current": now, "hourly": hourly, "daily": daily}


class FakeModel(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        allowed = self.path.startswith("/weather?latitude=") and self.headers.get("x-edge-secret") == "smoke"
        self.send_response(200 if allowed else 401)
        self.end_headers()
        self.wfile.write(json.dumps(fake_forecast() if allowed else {}).encode())

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        asked.append({"secret": self.headers.get("x-edge-secret"), **body})
        last = body["messages"][-1]
        shape = body.get("response_format", {}).get("json_schema", {}).get("schema", {}).get("properties", {})
        if shape:
            message = {"content": json.dumps(CROP if "is_crop" in shape else {"links": []} if "links" in shape else {"tasks": [{"title": "Plough the field", "detail": "The soil is ready.", "wait": False}]})}
        elif last["role"] == "user" and "Nadimicherla" in last["content"]:
            message = {"content": None, "tool_calls": [{"id": "1", "type": "function", "function": {"name": "weather_at", "arguments": '{"place": "Nadimicherla"}'}}]}
        else:
            message = {"content": f"**Answer** {len(asked)}"}
        reply = json.dumps({"choices": [{"message": message}]}).encode()
        self.send_response(200)
        self.end_headers()
        self.wfile.write(reply)

    def log_message(self, *_):
        pass


model = http.server.ThreadingHTTPServer(("127.0.0.1", 0), FakeModel)
threading.Thread(target=model.serve_forever, daemon=True).start()
env |= {"AI_URL": f"http://127.0.0.1:{model.server_port}/ai", "EDGE_SECRET": "smoke"}
if "--live" not in sys.argv:
    env |= {"WEATHER_URL": "http://127.0.0.1:9/", "WEATHER_RELAY_URL": f"http://127.0.0.1:{model.server_port}/weather"}
server = subprocess.Popen(["target/debug/smart-agri-server"], env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
log = []
threading.Thread(target=lambda: [log.append(l) for l in server.stdout], daemon=True).start()


def call(method, path, body=None, token=None, headers=None):
    h = {"Content-Type": "application/json", **(headers or {})}
    if token:
        h["Authorization"] = f"Bearer {token}"
    req = urllib.request.Request(BASE + path, method=method, headers=h, data=None if body is None else json.dumps(body).encode())
    try:
        with urllib.request.urlopen(req, timeout=60) as r:
            raw, status, head = r.read(), r.status, r.headers
    except urllib.error.HTTPError as e:
        raw, status, head = e.read(), e.code, e.headers
    try:
        return status, json.loads(raw), head
    except ValueError:
        return status, raw.decode(), head


def code_after(mark):
    for _ in range(50):
        found = re.findall(r"(?m)^(\d{6})$", "".join(log[mark:]))
        if found:
            return found[-1]
        time.sleep(0.1)
    raise AssertionError("no code was emailed")


def check(name, ok):
    print(("ok    " if ok else "FAIL  ") + name)
    if not ok:
        raise SystemExit("".join(log[-15:]))


NATIVE = {"X-Client": "native"}
try:
    for _ in range(100):
        try:
            if call("GET", "/health")[0] == 200:
                break
        except OSError:
            time.sleep(0.1)
    subprocess.run(["psql", os.environ["DATABASE_URL"], "-qc", VILLAGES], check=True)
    email = f"farmer{int(time.time())}@example.com"
    account = {"name": "Test Farmer", "email": email, "password": "green-field-1"}

    check("weak password refused", call("POST", "/auth/sign-up", {**account, "password": "short"})[0] == 400)
    mark = len(log)
    s, first, _ = call("POST", "/auth/sign-up", account)
    code = code_after(mark)
    check("sign up sends a code", s == 200)
    check("no account before the code", call("POST", "/auth/sign-in", {"email": email, "password": account["password"]})[0] == 401)
    wrong = "000000" if code != "000000" else "111111"
    check("wrong code refused", call("POST", "/auth/verify", {"id": first["id"], "code": wrong})[0] == 400)
    s, body, head = call("POST", "/auth/verify", {"id": first["id"], "code": code}, headers=NATIVE)
    token = body.get("token")
    check("phone app gets a token, no cookie", s == 200 and token and not head.get("Set-Cookie"))
    check("code works once", call("POST", "/auth/verify", {"id": first["id"], "code": code})[0] == 400)
    s, again, _ = call("POST", "/auth/sign-up", account)
    check("existing email looks the same", s == 200 and list(again) == ["id"])

    s, body, head = call("POST", "/auth/sign-in", {"email": email.upper(), "password": account["password"]})
    cookie = head.get("Set-Cookie", "")
    check("browser gets a protected cookie only", s == 200 and body["token"] is None and "HttpOnly" in cookie and "SameSite=Lax" in cookie)
    jar = {"Cookie": cookie.split(";")[0]}
    check("cookie signs in", call("GET", "/me", headers=jar)[1].get("email") == email)
    prefs = {"email": True, "dailySummary": True}
    check("other websites cannot use the cookie", call("PUT", "/channels", prefs, headers={**jar, "Origin": "https://evil.example"})[0] == 401)
    check("our website can", call("PUT", "/channels", prefs, headers={**jar, "Origin": WEB})[0] == 200)
    check("signed out is refused", call("GET", "/me")[0] == 401 and call("GET", "/weather", token="nope")[0] == 401)

    check("weather needs a farm", call("GET", "/weather", token=token)[0] == 400)
    farm = {"place": "Guntur, Andhra Pradesh", "latitude": 16.299, "longitude": 80.451}
    check("bad farm refused", call("PUT", "/farm", {**farm, "latitude": 120}, token)[0] == 400 and call("PUT", "/farm", {**farm, "place": " "}, token)[0] == 400)
    check("farm saved", call("PUT", "/farm", farm, token)[0] == 200 and call("GET", "/me", token=token)[1]["farm"] == farm)
    search = lambda q: call("GET", "/locations/search?q=" + urllib.parse.quote(q), token=token)[1]
    check("village found first in any spelling", all(search(q)[0]["place"] == "Nadimicherla, Kalakada, Annamayya, Andhra Pradesh" for q in ["Nadimicherla", "nadimcherla", "నడిమిచెర్ల"]))
    s, near, _ = call("GET", "/locations/nearby?latitude=13.832&longitude=78.684", token=token)
    check("GPS names the nearest village", s == 200 and near[0]["place"].startswith("Nadimicherla,"))
    ground = {"soilType": "red", "waterSource": "borewell"}
    check("ground is checked and saved", call("PUT", "/guide/ground", {**ground, "soilType": "blue"}, token)[0] == 400 and call("PUT", "/guide/ground", ground, token)[0] == 200)
    check("bad crops refused", call("PUT", "/guide/crop", {"name": "x<1", "sownOn": time.strftime("%Y-%m-%d")}, token)[0] == 400 and call("PUT", "/guide/crop", {"name": "jowar", "sownOn": "2001-01-01"}, token)[0] == 400)
    check("no crop to move", call("PATCH", "/guide/crop", {"sownOn": time.strftime("%Y-%m-%d")}, token)[0] == 400)
    check("chats need sign-in and start empty", call("GET", "/chats")[0] == 401 and call("GET", "/chats", token=token)[1] == [])
    check("alerts start empty", call("GET", "/alerts", token=token)[1] == [])
    check("jobs need a QStash signature", call("POST", "/jobs/check", {})[0] == 401 and call("POST", "/jobs/deliver", {"id": first["id"]}, headers={"Upstash-Signature": "x"})[0] == 401)

    if "--live" not in sys.argv:
        s, w, _ = call("GET", "/weather", token=token)
        check("weather still loads when direct calls are refused", s == 200 and w["now"]["temperature"] == 27.5 and len(w["days"]) == 5)
        check("home page loads with it", call("GET", "/today", token=token)[0] == 200)

    if "--live" in sys.argv:
        s, w, _ = call("GET", "/weather", token=token)
        check("live weather", s == 200 and len(w["days"]) == 5 and all("spray" in d["work"] for d in w["days"]) and len(w["hours"]) == 24)
        s, place, _ = call("GET", "/locations/reverse?latitude=16.30&longitude=80.44", token=token)
        check(f"name a GPS point: {place}", s == 200)
        check("alert check runs", call("POST", "/alerts/check", token=token)[0] == 200)
        ask = lambda text: call("POST", "/assistant/messages", {"text": text}, token)
        check("chat needs sign-in", call("GET", "/assistant/messages")[0] == 401)
        check("chat starts empty", call("GET", "/assistant/messages", token=token)[1] == [])
        check("empty question refused", ask("  ")[0] == 400 and ask("x" * 501)[0] == 400)
        s, first_answer, _ = ask("Will it rain?")
        check("assistant answers in plain text", s == 200 and first_answer == {"role": "assistant", "content": "Answer 1"})
        system = asked[0]["messages"][0]["content"]
        check("it sees the farm's live data", asked[0]["secret"] == "smoke" and "Guntur" in system and "(tomorrow)" in system and "Karthi now:" in system)
        ask("And the day after?")
        check("it remembers the chat", [m["content"] for m in asked[1]["messages"][1:]] == ["Will it rain?", "Answer 1", "And the day after?"])
        ask("Weather in Nadimicherla?")
        looked_up = asked[3]["messages"][-1]
        check("it looks up other places", looked_up["role"] == "tool" and "Place: Nadimicherla" in looked_up["content"])
        check("chat is saved", len(call("GET", "/assistant/messages", token=token)[1]) == 6)
        check("new chat forgets", call("DELETE", "/assistant/messages", token=token)[0] == 200 and call("GET", "/assistant/messages", token=token)[1] == [])
        chats = call("GET", "/chats", token=token)[1]
        check("past chat is listed", len(chats) == 1 and chats[0]["title"] == "Will it rain?" and not chats[0]["open"])
        s, turns, _ = call("PUT", f"/chats/{chats[0]['id']}", {}, token)
        check("past chat opens again", s == 200 and len(turns) == 6 and len(call("GET", "/assistant/messages", token=token)[1]) == 6)
        check("past chat can be deleted", call("DELETE", f"/chats/{chats[0]['id']}", token=token)[0] == 200 and call("GET", "/chats", token=token)[1] == [])
        s, start, _ = call("PUT", "/guide/crop", {"name": "jowar", "sownOn": time.strftime("%Y-%m-%d")}, token)
        s, day, _ = call("GET", "/today", token=token)
        check(f"crop plan starts: {start}", s == 200 and day["crop"]["day"] in (0, 1) and [x["state"] for x in day["crop"]["steps"]][:3] == ["done", "now", "later"])
        check("tasks for the day", call("GET", "/guide/tasks", token=token)[1][0]["title"] == "Plough the field")
        check("crop can be removed", call("DELETE", "/guide/crop", token=token)[0] == 200 and call("GET", "/today", token=token)[1]["crop"] is None)
        print("      alerts:", [a["title"] for a in call("GET", "/alerts", token=token)[1]])

    mark = len(log)
    s, ticket, _ = call("POST", "/auth/forgot", {"email": email})
    s, body, _ = call("POST", "/auth/reset", {"id": ticket["id"], "code": code_after(mark), "password": "new-field-22"}, headers=NATIVE)
    check("password reset", s == 200)
    check("reset signs out other devices", call("GET", "/me", token=token)[0] == 401)
    token = body["token"]
    check("old password refused", call("POST", "/auth/sign-in", {"email": email, "password": account["password"]})[0] == 401)
    check("unknown email gets no hint", call("POST", "/auth/forgot", {"email": "nobody@example.com"})[0] == 200)
    check("delete needs the password", call("DELETE", "/me", {"password": "wrong"}, token)[0] == 400)
    check("account deleted", call("DELETE", "/me", {"password": "new-field-22"}, token)[0] == 200 and call("GET", "/me", token=token)[0] == 401)
    results = [call("POST", "/auth/sign-in", {"email": "nobody@example.com", "password": "guess-guess"})[0] for _ in range(9)]
    check("repeated guesses blocked", results == [401] * 8 + [429])
    print("All checks passed")
finally:
    server.terminate()

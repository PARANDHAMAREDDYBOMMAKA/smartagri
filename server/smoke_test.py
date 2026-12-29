import http.server, json, os, re, subprocess, sys, threading, time, urllib.error, urllib.request

PORT = os.environ.get("SMOKE_PORT", "8099")
BASE = f"http://localhost:{PORT}/api"
WEB = "http://localhost:8081"
if "neon.tech" in os.environ["DATABASE_URL"]:
    sys.exit("Refusing to run against Neon. Use a throwaway database.")

blank = ["UPSTASH_REDIS_REST_URL", "UPSTASH_REDIS_REST_TOKEN", "QSTASH_TOKEN", "BREVO_API_KEY", "EMAIL_FROM", "APP_ENV", "WEB_ORIGIN"]
env = {**os.environ, **{k: "" for k in blank}, "PORT": PORT}
asked = []


class FakeModel(http.server.BaseHTTPRequestHandler):
    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        asked.append({"secret": self.headers.get("x-edge-secret"), **body})
        last = body["messages"][-1]
        if last["role"] == "user" and "Vijayawada" in last["content"]:
            message = {"content": None, "tool_calls": [{"id": "1", "type": "function", "function": {"name": "weather_at", "arguments": '{"place": "Vijayawada"}'}}]}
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
server = subprocess.Popen(["target/debug/smart-agri-server"], env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
log = []
threading.Thread(target=lambda: [log.append(l) for l in server.stdout], daemon=True).start()


def call(method, path, body=None, token=None, headers=None):
    h = {"Content-Type": "application/json", **(headers or {})}
    if token:
        h["Authorization"] = f"Bearer {token}"
    req = urllib.request.Request(BASE + path, method=method, headers=h, data=None if body is None else json.dumps(body).encode())
    try:
        with urllib.request.urlopen(req, timeout=40) as r:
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
    check("alerts start empty", call("GET", "/alerts", token=token)[1] == [])
    check("jobs need a QStash signature", call("POST", "/jobs/check", {})[0] == 401 and call("POST", "/jobs/deliver", {"id": first["id"]}, headers={"Upstash-Signature": "x"})[0] == 401)

    if "--live" in sys.argv:
        s, w, _ = call("GET", "/weather", token=token)
        check("live weather", s == 200 and len(w["days"]) == 5 and all("spray" in d["work"] for d in w["days"]) and len(w["hours"]) == 24)
        for q, expected in [("tena", "Tenali"), ("gunt", "Guntur"), ("522201", "Tenali"), ("500081", "Telangana")]:
            s, places, _ = call("GET", f"/locations/search?q={q}", token=token)
            names = [p["place"] for p in places] if s == 200 else places
            check(f"suggest for {q}: {names}", s == 200 and any(expected in n for n in names))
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
        check("it sees the farm's live data", asked[0]["secret"] == "smoke" and "Guntur" in system and "(tomorrow)" in system and "Season:" in system)
        ask("And the day after?")
        check("it remembers the chat", [m["content"] for m in asked[1]["messages"][1:]] == ["Will it rain?", "Answer 1", "And the day after?"])
        ask("Weather in Vijayawada?")
        looked_up = asked[3]["messages"][-1]
        check("it looks up other places", looked_up["role"] == "tool" and looked_up["content"].startswith("Place: Vijayawada"))
        check("chat is saved", len(call("GET", "/assistant/messages", token=token)[1]) == 6)
        check("new chat forgets", call("DELETE", "/assistant/messages", token=token)[0] == 200 and call("GET", "/assistant/messages", token=token)[1] == [])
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

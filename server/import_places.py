import csv, io, json, os, subprocess, sys, time, urllib.parse, urllib.request

HOSTS = ["https://overpass-api.de/api/interpreter", "https://overpass.private.coffee/api/interpreter"]
KINDS = "city|town|village|hamlet|suburb|neighbourhood"


def ask(query):
    body = urllib.parse.urlencode({"data": query}).encode()
    for attempt in range(6):
        host = HOSTS[attempt % len(HOSTS)]
        try:
            request = urllib.request.Request(host, data=body, headers={"User-Agent": "smart-agri-app/1.0"})
            with urllib.request.urlopen(request, timeout=200) as reply:
                answer = json.load(reply)
            if not answer.get("remark"):
                return answer["elements"]
        except OSError:
            pass
        time.sleep(8 * (attempt + 1))
    sys.exit("The map service did not answer. Try again later.")


def english(tags):
    name = tags.get("name:en") or tags.get("name") or ""
    return name.strip() if name.isascii() else ""


def places_in(state):
    query = f"""[out:json][timeout:180][maxsize:900000000];
area["ISO3166-2"="{state}"][admin_level=4]->.state;
rel(area.state)[boundary=administrative][admin_level=5];
foreach->.district(
  .district out tags;
  .district map_to_area->.inside;
  rel(area.inside)[boundary=administrative][admin_level=6];
  foreach->.mandal(
    .mandal out tags;
    .mandal map_to_area->.within;
    node(area.within)[place~"^({KINDS})$"][name];
    out body qt;
  );
);"""
    district = mandal = None
    for element in ask(query):
        tags = element.get("tags", {})
        if element["type"] == "relation":
            if tags.get("admin_level") == "5":
                district = english(tags).removesuffix(" district").removesuffix(" District")
            else:
                mandal = english(tags).removesuffix(" mandal").removesuffix(" Mandal")
            continue
        name = english(tags)
        if name and mandal and district:
            yield [element["id"], name, tags.get("name:te") or "", tags["place"], mandal, district, element["lat"], element["lon"]]


def main():
    database = os.environ["DATABASE_URL"]
    for pair in sys.argv[1:]:
        code, state = pair.split("=")
        rows = {row[0]: row for row in places_in(code)}
        if len(rows) < 1000:
            sys.exit(f"Only {len(rows)} places came back for {state}, so nothing was changed.")
        table = io.StringIO()
        csv.writer(table, lineterminator="\n").writerows([*row[:6], state, *row[6:]] for row in rows.values())
        script = f"""BEGIN;
CREATE TEMP TABLE fresh (LIKE villages) ON COMMIT DROP;
COPY fresh FROM STDIN WITH (FORMAT csv);
{table.getvalue()}\\.
DELETE FROM villages WHERE state = '{state}';
INSERT INTO villages SELECT * FROM fresh ON CONFLICT (id) DO NOTHING;
COMMIT;
"""
        done = subprocess.run(["psql", database, "-q", "-v", "ON_ERROR_STOP=1"], input=script, text=True)
        if done.returncode:
            sys.exit(f"{state} could not be saved.")
        print(f"{state}: {len(rows)} places")


main()

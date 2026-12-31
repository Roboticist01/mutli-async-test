import tomllib
import os
import json
import re
import sys
import subprocess

def eprint(*args, **kwargs):
    print(*args, file=sys.stderr, **kwargs)

def load_parsers(path):
    with open(path, 'rb') as f:
        toml = tomllib.load(f)
        parsers = toml["git"]["commit_parsers"]
        return parsers

def get_pr():
    event_path = os.environ["GITHUB_EVENT_PATH"]
    with open(event_path, encoding="utf-8") as f:
        return json.load(f)["pull_request"]

#This method will print an error and terminate with a non-zero exit code if title doesn't match any parser
def validate_title_and_get_label(title, tag_mappings, all_regexes):
    for mapping in tag_mappings:
        if mapping["message"] == ".*":
            continue

        if mapping["regex"].prefixmatch(title):
            if mapping["skip"]:
                return None
            else:
                return mapping["group"]

    eprint("Failed to validate the title against the commit conventions! You should match on of the following regular expressions:", all_regexes)
    sys.exit(-1)


def get_tag_mappings(parsers):
    comment_stripper = re.compile(r"<!--.*?-->")
    mapping = []
    all_msgs = []
    for parser in parsers:

        msg = parser.get("message", parser.get("body"))
        all_msgs.append(msg)

        skip = parser.get("skip", False)

        mapping.append({
            "message": msg,
            "regex": re.compile(msg),
            "group": comment_stripper.sub('', parser["group"].rstrip("s")) if not skip else None,
            "skip": skip
        })
    return mapping, all_msgs

def label_pr(number, label, current_labels):
    if label in current_labels:
        return

    ensure_label(label)

    subprocess.run(["gh", "pr", "edit", str(number), "--add-label", label], check=True)

def ensure_label(label):
    run = subprocess.run(["gh", "label", "list", "--json", "name", "--limit", "10000"], check=True, capture_output=True)
    labels = json.loads(run.stdout)

    for cur_label in labels:
        if cur_label["name"] == label:
            return

    subprocess.run(["gh", "label", "create", label], check=True)

def main():
    repo_path = os.environ["GITHUB_WORKSPACE"]
    parsers = load_parsers(os.path.join(repo_path, ".config", "cliff.toml"))

    pr_data = get_pr()
    pr_title = pr_data["title"]
    pr_number = pr_data["number"]

    label_mappings, all_regexes = get_tag_mappings(parsers)

    label = validate_title_and_get_label(pr_title, label_mappings, all_regexes)

    if label:
        label_pr(pr_number, label, [l["name"] for l in pr_data["labels"]])

if __name__ == "__main__":
    main()
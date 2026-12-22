"""Upload the signed bundle to Central and require a completed deployment.

This helper runs only in the protected tag job. It never prints credentials.
"""

import base64
import json
import os
import pathlib
import sys
import time
import urllib.parse
import urllib.request
import uuid

API = "https://central.sonatype.com/api/v1/publisher"


def publish(bundle: pathlib.Path) -> None:
    """Upload a Maven repository zip and wait for automatic publication."""
    credentials = f"{os.environ['CENTRAL_USERNAME']}:{os.environ['CENTRAL_PASSWORD']}"
    token = base64.b64encode(credentials.encode()).decode("ascii")
    boundary = "orbit-" + uuid.uuid4().hex
    body = (
        f"--{boundary}\r\n"
        'Content-Disposition: form-data; name="bundle"; filename="bundle.zip"\r\n'
        "Content-Type: application/zip\r\n\r\n"
    ).encode() + bundle.read_bytes() + f"\r\n--{boundary}--\r\n".encode()
    headers = {
        "Authorization": "Bearer " + token,
        "Content-Type": "multipart/form-data; boundary=" + boundary,
    }
    request = urllib.request.Request(
        API + "/upload?publishingType=AUTOMATIC", body, headers, method="POST"
    )
    with urllib.request.urlopen(request, timeout=120) as response:
        deployment = response.read().decode().strip().strip('"')
    print("Central accepted the signed bundle; waiting for publication.")
    for _ in range(90):
        request = urllib.request.Request(
            API + "/status?id=" + urllib.parse.quote(deployment, safe=""),
            b"",
            {"Authorization": "Bearer " + token},
            method="POST",
        )
        with urllib.request.urlopen(request, timeout=60) as response:
            status = json.load(response)
        state = status.get("deploymentState")
        print("Central deployment state:", state)
        if state == "PUBLISHED":
            return
        if state == "FAILED":
            raise SystemExit("Central rejected the bundle: " + json.dumps(status.get("errors", {})))
        time.sleep(10)
    raise SystemExit("Central did not finish publication within 15 minutes; check the portal before retrying.")


if __name__ == "__main__":
    if len(sys.argv) != 3 or sys.argv[1] != "publish":
        raise SystemExit("usage: central.py publish BUNDLE.zip")
    publish(pathlib.Path(sys.argv[2]))

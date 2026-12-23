"""Upload the signed bundle to Central and require a completed deployment.

This helper runs only in the protected tag job. It never prints credentials.
"""

import base64
import http.client
import json
import os
import pathlib
import sys
import time
import urllib.parse
import uuid

HOST = "central.sonatype.com"
PATH = "/api/v1/publisher"
REJECTED = "Central rejected the bundle: "
TIMEOUT_MESSAGE = (
    "Central did not finish publication within 15 minutes; check the portal before retrying."
)
USAGE = "usage: central.py publish BUNDLE.zip"


def _post(path: str, body: bytes, headers: dict[str, str], timeout: int) -> bytes:
    """POST over HTTPS to Central and return the body of a 2xx answer."""
    connection = http.client.HTTPSConnection(HOST, timeout=timeout)
    try:
        connection.request("POST", PATH + path, body, headers)
        response = connection.getresponse()
        data = response.read()
        if response.status >= 400:
            message = f"Central answered HTTP {response.status}"
            raise SystemExit(message)
        return data
    finally:
        connection.close()


def _deployment_id(answer: bytes) -> str:
    """Return the deployment id from an upload answer."""
    return answer.decode().strip().strip('"')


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
    deployment = _deployment_id(_post("/upload?publishingType=AUTOMATIC", body, headers, 120))
    print("Central accepted the signed bundle; waiting for publication.")
    for _ in range(90):
        status = json.loads(
            _post(
                "/status?id=" + urllib.parse.quote(deployment, safe=""),
                b"",
                {"Authorization": "Bearer " + token},
                60,
            )
        )
        state = status.get("deploymentState")
        print("Central deployment state:", state)
        if state == "PUBLISHED":
            return
        if state == "FAILED":
            raise SystemExit(REJECTED + json.dumps(status.get("errors", {})))
        time.sleep(10)
    raise SystemExit(TIMEOUT_MESSAGE)


if __name__ == "__main__":
    if len(sys.argv) != 3 or sys.argv[1] != "publish":
        raise SystemExit(USAGE)
    publish(pathlib.Path(sys.argv[2]))

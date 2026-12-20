---
"auth-service": minor
---

New service-key route `POST /v1/service/workspaces/existence`: send 1 to 500 Workspace ids and get, for each distinct id in request order, whether the Workspace row still exists (an archived Workspace exists). Registry uses it to find the data of Workspaces that were deleted here (registry#661).

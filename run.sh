#!/bin/bash

set -eoux pipefail

CMD="
cd /arceos && make run A=case0 2>&1 | ansi2txt | tee make_run.txt
"

podman build -t arceos .
podman run -v .:/arceos -d --name arceos-test --replace --rm arceos sleep infinity
# 连接容器（所有状态在容器结束前保留）
podman exec -it arceos-test sh -c "$CMD"
podman exec -it arceos-test fish 

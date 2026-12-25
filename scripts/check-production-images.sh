#!/usr/bin/env bash
# Builds every starter the way a publish does, pushes each as a container image to a registry on
# this computer, starts it as a container host would (its own port, not root), and opens its first
# page. Needs Docker. Usage: scripts/check-production-images.sh [stack...]
set -euo pipefail
cd "$(dirname "$0")/../backend"

stacks=("$@")
[ ${#stacks[@]} -gt 0 ] || stacks=(sveltekit react vue astro static)
run="nomi-image-check-$$"
work="$(mktemp -d)"
cleanup() {
	docker ps -aq --filter "label=$run" | while read -r id; do docker rm -f "$id" >/dev/null 2>&1 || true; done
	rm -rf "$work"
}
trap cleanup EXIT

cargo build -q -p nomi-server --example production_image
example="${CARGO_TARGET_DIR:-target}/debug/examples/production_image"
# A port named here: Docker Desktop's engine can't pull from one the system picked.
registry="127.0.0.1:$((20000 + RANDOM % 20000))"
docker run -d --label "$run" --name "$run" -p "$registry:5000" registry:2 >/dev/null

check() {
	local stack=$1 box="$run-$1-build" app="$run-$1-app" reference port body=""
	docker run -d --platform linux/amd64 --label "$run" --name "$box" node:22-bookworm-slim sleep infinity >/dev/null
	reference="$("$example" "$stack" "$registry" "$box")" || return 1
	docker rm -f "$box" >/dev/null
	docker pull -q --platform linux/amd64 "$reference" >/dev/null || return 1
	docker run -d --platform linux/amd64 --label "$run" --name "$app" -e PORT=8080 -p 127.0.0.1::8080 "$reference" >/dev/null || return 1
	port="$(docker port "$app" 8080/tcp | head -1 | sed 's/.*://')"
	for _ in $(seq 60); do
		if body="$(curl -fsS "http://127.0.0.1:$port/" 2>/dev/null)"; then break; fi
		sleep 1
	done
	if ! grep -qi '<html\|<!doctype html' <<<"$body"; then
		echo "$stack: no page came back"
		docker logs "$app" 2>&1 | tail -20
		return 1
	fi
	[ "$(docker exec "$app" id -u)" = 1000 ] || { echo "$stack: runs as root"; return 1; }
	echo "$stack: runs ($reference)"
}

pids=()
for stack in "${stacks[@]}"; do
	check "$stack" >"$work/$stack.log" 2>&1 &
	pids+=($!)
done
failed=0
for i in "${!stacks[@]}"; do
	wait "${pids[$i]}" || failed=1
	cat "$work/${stacks[$i]}.log"
done
exit $failed

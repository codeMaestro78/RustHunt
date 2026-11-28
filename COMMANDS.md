# RustHunt command reference

Commands are grouped by **where to run them**. Lines beginning with `#` explain
the next command; do not type placeholders such as `<instance-id>` literally.

**Current status:** all 52 challenges have browser editing workspaces, but
browser Check, Run, and Test do not execute edited code. The worker and
interview start remain disabled until isolation, recovery, and admission are
implemented and qualified. The two recorded starters are not live results.

## 1. Local computer: project and tools

```bash
# Start here in a terminal on your own computer.
cd /home/devarshi-lalani09/Projects/rustforge

# Check where you are and inspect changes before running Git commands.
pwd
git status --short

# Check the required tools. The web project targets Node 24.
node --version
npm --version
rustc --version
cargo --version
rustup toolchain list
docker --version
aws --version

# Install the pinned Rust toolchain if it is missing.
rustup toolchain install 1.89.0
```

The project is a standalone Git repository. The original first commit contains
only `README.md`; the remaining project files may still be untracked. Do not
assume untracked files are backed up on GitHub.

## 2. Local computer: website and API

```bash
cd /home/devarshi-lalani09/Projects/rustforge

# Start the Next.js website AND its backend API on port 3000.
# Keep this terminal open; press Ctrl+C in this terminal to stop it.
npm --prefix web run dev
```

Open **http://127.0.0.1:3000**. Use that exact host for local sign-in because
the configured callback uses `127.0.0.1`, not `localhost`.

In another terminal:

```bash
# Check whether the site responds.
curl -I http://127.0.0.1:3000/

# Find the process listening on port 3000.
ss -ltnp '( sport = :3000 )'

# If you started the server in a terminal, return there and press Ctrl+C.
# Do not stop a process until you have identified its PID and owner.

# Read development logs. They may contain request details: do not share
# authentication links, tokens, cookies, database URLs, or passwords.
tail -n 50 /home/devarshi-lalani09/Projects/rustforge/web/.next/dev/logs/next-development.log
```

There is **no separate backend start command**: Next.js serves the API with the
website. Supabase supplies authentication and PostgreSQL. The Rust execution
worker is separate and currently disabled.

```bash
cd /home/devarshi-lalani09/Projects/rustforge

# Run lint and TypeScript checks.
npm --prefix web run lint
npm --prefix web run typecheck

# If dependencies are missing, install exactly what the lockfile specifies.
# npm ci replaces web/node_modules; don't use it if you have local edits there.
npm --prefix web ci

# Production build: stop the development server first to avoid sharing .next.
npm --prefix web run build

# Serve the production build on port 3000; Ctrl+C stops it.
npm --prefix web run start
```

### Browser tests

```bash
cd /home/devarshi-lalani09/Projects/rustforge

# Against the already-running development server.
PLAYWRIGHT_BASE_URL=http://127.0.0.1:3000 npm --prefix web test

# Run a focused test by name.
PLAYWRIGHT_BASE_URL=http://127.0.0.1:3000 npm --prefix web test -- --grep 'borrowing challenge opens'

# Alternatively, stop the dev server, build, then run tests against the
# production server that Playwright starts on port 3412.
npm --prefix web run build
npm --prefix web test

# If Playwright reports its Chromium browser is missing, install it.
cd web
npx playwright install chromium
cd ..
```

Tests requiring a disposable database are skipped without their test-specific
environment variables. Never point those tests at Supabase or production.
See [database test setup](platform/db/README.md#api-tests) before running them.

## 3. Local computer: Supabase setup and migrations

The practice migrations have already been applied to the configured project.
The privileged migration URL must never be used by the running app.

```bash
cd /home/devarshi-lalani09/Projects/rustforge

# Check that private environment files exist and are ignored by Git.
# Do not print their contents or share screenshots of them.
ls -l web/.env.local web/.env.migrate.local
git check-ignore web/.env.local web/.env.migrate.local

# Restrict local access to the files if they exist.
chmod 600 web/.env.local web/.env.migrate.local

# For a NEW database only: after preparing .env.migrate.local as documented,
# apply practice migrations 001 and 002. Safe to rerun on a managed schema;
# it refuses an unknown existing schema or changed migration history.
npm --prefix web run db:migrate

# For initial local setup only: create .env.local using the restricted app role.
# It refuses to overwrite an existing .env.local.
npm --prefix web run db:prepare-local
```

`web/.env.local` needs the restricted `DATABASE_URL`, the Supabase project URL,
the **publishable** key, and `RUSTFORGE_APP_ORIGIN`. Never put an admin
database URL, Supabase secret/service-role key, or AWS credentials in it.
Keep the migration URL and app password private. The CA certificate path in the
database URL must exist on the machine running the app.

Supabase Auth local settings:

- Site URL: `http://127.0.0.1:3000`
- Allowed redirect: `http://127.0.0.1:3000/api/auth/callback`
- Open the emailed link in the same browser that requested it.
- Supabase's default email service is restricted and rate-limited; see its
  current dashboard settings.

Migrations `003` and `004` concern the disabled runner. **Do not apply them
blindly**; see [runner migration and fencing instructions](platform/runner/README.md#durable-jobs).

## 4. Local computer: challenge CLI and Cargo

These commands run trusted local curriculum files on **your own computer**.
Do not use them to run code submitted by untrusted users.

```bash
cd /home/devarshi-lalani09/Projects/rustforge

# View the CLI's actual supported commands.
cargo run --locked -p rustforge -- --help

# Browse challenges and start one.
cargo run --locked -p rustforge -- list
cargo run --locked -p rustforge -- list --level fundamentals
cargo run --locked -p rustforge -- start fundamentals/06-borrowing

# Check or test your local work, reveal a hint, and track progress.
cargo run --locked -p rustforge -- check fundamentals/06-borrowing
cargo run --locked -p rustforge -- test fundamentals/06-borrowing
cargo run --locked -p rustforge -- hint fundamentals/06-borrowing --level 1
cargo run --locked -p rustforge -- status
cargo run --locked -p rustforge -- next

# Mark a challenge complete only after solving it; this runs its tests.
cargo run --locked -p rustforge -- complete fundamentals/06-borrowing

# Run checks for the default tooling members. Starters are intentionally broken.
cargo test --locked
cargo check --locked
cargo clippy --locked --all-targets -- -D warnings
cargo fmt --all --check

# Check an untouched starter against its expected failure.
cargo run --locked -p rustforge -- verify fundamentals/06-borrowing
```

`complete` updates ignored local progress under `.rustforge/`. Check and test
may fail until you repair the intentionally broken challenge.

## 5. Local computer: catalog and runner development

```bash
cd /home/devarshi-lalani09/Projects/rustforge

# Test catalog generation and verify generated files against the starters.
cargo +1.89.0 test --locked --offline --manifest-path platform/catalog/Cargo.toml
cargo +1.89.0 run --locked --offline --manifest-path platform/catalog/Cargo.toml -- --check

# Regenerate catalog and starter bundles only when intentionally updating them.
# This writes generated files; review changes before using it.
cargo +1.89.0 run --locked --manifest-path platform/catalog/Cargo.toml

# Format-check and test the private runner implementation.
cargo fmt --manifest-path platform/runner/Cargo.toml --check
cargo +1.89.0 test --locked --offline --manifest-path platform/runner/Cargo.toml

# Build the runner binary; building it does not start execution.
cargo +1.89.0 build --release --locked --offline --manifest-path platform/runner/Cargo.toml
```

`--offline` requires dependencies already cached. A failed runtime check on the
local computer is expected if Docker has no `runsc`. Never remove the runner
safety gate or use ordinary Docker as a fallback for learner code.

## 6. AWS: start, stop, and inspect the VM

The VM consumes **Free-plan credits while running**, even when idle. EBS storage
and public IPv4 may consume credits separately. The Free plan expires when its
credit or term ends. Monitor **AWS Console → Billing → Free plan / Credits**.
Do not upgrade to Paid or activate paid-only services if avoiding charges.

In the AWS Console, select **Asia Pacific (Sydney)** → **EC2 → Instances** →
select `rusthunt-worker` → **Instance state → Start instance** or **Stop
instance**. Do **not** choose Terminate. After a stop/start, the public IP can
change; look up the current address before connecting.

Optional AWS CLI commands, after configuring your own credentials privately:

```bash
# Use the Sydney region and your actual EC2 instance ID.
export AWS_REGION=ap-southeast-2
export INSTANCE_ID='<your-instance-id>'

# Inspect state and current public IP. Treat the output as private.
aws ec2 describe-instances --region "$AWS_REGION" --instance-ids "$INSTANCE_ID" \
  --query 'Reservations[].Instances[].[InstanceId,State.Name,PublicIpAddress]' --output table

# Starting consumes credits. Run only when you intend to use the VM.
aws ec2 start-instances --region "$AWS_REGION" --instance-ids "$INSTANCE_ID"
aws ec2 wait instance-running --region "$AWS_REGION" --instance-ids "$INSTANCE_ID"

# Stop this exact VM when finished; retained storage can still consume credits.
aws ec2 stop-instances --region "$AWS_REGION" --instance-ids "$INSTANCE_ID"
aws ec2 wait instance-stopped --region "$AWS_REGION" --instance-ids "$INSTANCE_ID"
```

Use an IAM identity with appropriate permissions. Do not paste AWS access keys or
session tokens into chat, Git, shell commands, or project files.

## 7. Local computer: SSH into the AWS VM

```bash
# Ensure only your user can read the private key.
chmod 400 ~/Downloads/rusthunt-worker.pem

# Replace the placeholder with the VM's CURRENT public IPv4 from EC2.
ssh -i ~/Downloads/rusthunt-worker.pem -o IdentitiesOnly=yes ubuntu@<current-public-ip>
```

On first connection, independently verify the ED25519 fingerprint against the
EC2 instance system log before accepting it. Keep SSH ingress limited to your
current IPv4 `/32`; update the security group if your home IP changes. Never
share the private key. Type `exit` to leave the VM.

## 8. AWS VM: Docker and gVisor inspection

Run these **after SSH connects to the dedicated VM**, not on the shared local
machine. Docker commands require `sudo` unless permissions have been deliberately
configured. Docker daemon access is effectively root access; do not grant it to
learner code.

```bash
# Check the VM platform, Docker service, and registered runtimes.
uname -m
docker --version
runsc --version
sudo systemctl status docker --no-pager
sudo docker info --format '{{json .Runtimes}}'

# Inspect container IDs and states. Do not remove unrelated containers.
sudo docker ps -a

# Check Docker's reported resource-limit capabilities.
sudo docker info --format '{{json .}}' | python3 -c 'import json,sys; d=json.load(sys.stdin); print({k:v for k,v in d.items() if any(x in k.lower() for x in ("cpu","quota","memory","swap","pids"))})'

# Inspect free disk space and Docker disk usage.
df -h /
sudo docker system df

# Check recent daemon logs; redact sensitive details before sharing.
sudo journalctl -u docker --no-pager -n 50
```

On this VM, `runsc` was installed and the following trusted image passed a
preliminary offline smoke test. Pulling images uses storage and network credits.

```bash
# Pull the official pinned-toolchain image for testing, then inspect its digest.
sudo docker pull --platform=linux/amd64 rust:1.89.0
sudo docker image inspect rust:1.89.0 --format '{{json .RepoDigests}}'

# Harmless runtime smoke test using only a trusted image; this is NOT an
# isolation audit and does not enable learner-code execution.
sudo docker run --rm --runtime=runsc --network=none --read-only \
  --user=65534:65534 --cap-drop=ALL --security-opt=no-new-privileges \
  --cpus=2 --memory=768m --memory-swap=768m --pids-limit=128 \
  --tmpfs /tmp:rw,exec,nosuid,nodev,size=512m,mode=1777 \
  --entrypoint /usr/local/cargo/bin/cargo \
  rust@sha256:57407b378b2b6e07b48a6135a20c87cc22ea6e249c0acf6cb1833ead3cf116e9 --version
```

The previously tested digest is shown for reproducibility; check that it is
available and approved before reuse. These commands do not configure a public
runner, authenticate users, qualify isolation, or make the 52 workspaces
executable. See [runner safety and recovery](platform/runner/README.md).

## 9. Git: inspect and share changes

```bash
cd /home/devarshi-lalani09/Projects/rustforge

# Review status, branch, remote, and tracked changes.
git status --short
git branch --show-current
git remote -v
git --no-pager diff
git --no-pager log --oneline -5

# Preview untracked files, then review what you want to add.
git ls-files --others --exclude-standard

# Stage specific reviewed files only; replace the example with real paths.
git add COMMANDS.md
git --no-pager diff --cached

# Commit only when you intend to do so.
git commit -m "docs: add command reference"

# Push only when you explicitly intend to publish the reviewed commit.
git push -u origin main
```

Never commit `.env` files, private keys, credentials, or database URLs. Avoid
`git add .` until you have reviewed all untracked files. Do not reset or discard
work to resolve errors without a backup and explicit intent.

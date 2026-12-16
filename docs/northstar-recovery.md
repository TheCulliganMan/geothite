# Private North Star recovery

Use [the offline snapshot tool](../tools/northstar-snapshot.py) on a trusted
Linux maintenance host outside the serving image. It needs Python 3.10 or
later, [age](https://github.com/FiloSottile/age/blob/main/doc/age.1.ronn)
and [Minisign](https://jedisct1.github.io/minisign/). This procedure is
for an approved maintenance window or an isolated recovery exercise.
No production recovery has been demonstrated here.

## Prepare

- Assign a service owner and a key custodian. Proposed recovery objectives
  are at most 24 hours of lost server updates and restoration of the
  local-play site within four hours. Measure the actual gap, outage and
  time to restore before committing to either. Reopening online access
  also requires a decision about identity recovery.
- Use a private encrypted filesystem, sufficient free memory for the JSON
  and encrypted copies, trusted executable paths and a shell with tracing
  and core dumps disabled. Run as the service data owner. Keep all outputs
  outside web roots, Git, application volumes and shared logs.
- Keep a dedicated age recipients file and protected Minisign signing key
  on the maintenance side. Keep the age decryption identity and independently
  pinned Minisign verification key with the recovery custodian. Keep service
  signing keys and their rotation history in a separate protected key store.
  The commands below use operator-supplied **file paths** only.
- Record the release image ID, schema, UTC checkpoint time, target volume
  identity and authorized signing key in a protected incident or release
  record. Track the latest approved snapshot independently to reject
  rollback to an older, correctly signed archive.

## Capture a consistent checkpoint

Drain connected players under the existing deployment guard. Stop only
the game service cleanly. Confirm the final persistence operation succeeded,
no process can write to its dedicated volume and automatic restarts are
paused for this window. Use a stopped local volume or its consistent
read-only filesystem snapshot. Keep the original intact. The `--stopped`
flag records the operator's assertion. The tool also takes the browser
session lock on current volumes. Legacy volumes have no cooperating lock.

Set `DATA` to the data directory and `BACKUP` to a fresh path beneath a
private parent. For a pre-migration volume only, add `--legacy` if both
the sessions directory and safety table have never existed.

Before the first player activity, `users.json`, `ratings.json` and
`leaderboards.json` may not exist yet. The first safety preference may
also be pending. For each table known to have never existed, add
`--uninitialized` followed by its filename, such as `--uninitialized safety.json`.
This preserves its absence through restore and refuses to skip an existing
file. Legacy mode already accounts for the missing safety table.

```sh
umask 077
ulimit -c 0
python3 tools/northstar-snapshot.py backup --stopped \
  --recipients "$AGE_RECIPIENTS" --signing-key "$BACKUP_SIGNING_KEY" \
  "$DATA" "$BACKUP"
```

The snapshot covers users, ratings, leaderboards, safety preferences,
session verifiers, recovery verifiers and retired identities. Temporary
reports, chat, regenerated content and service keys are excluded. The
tool requires the expected tables, caps each at 32 MiB, and limits the
encrypted snapshot to 192 MiB and 65,536 identity rows. Missing or invalid
inputs require investigation. Never create dummy tables to bypass a failure.

Only accept a successful exit and the pair `snapshot.age` and `snapshot.sig`.
Quarantine partial outputs. Restart the original service through the
existing guard when authorized. Transfer both files to restricted off-host
storage with deletion protection and a defined retention schedule. Protect
backups as player data. Record backup age and any missed checkpoint.

## Restore in isolation

Use a separate host or private volume without public ingress or production
mounts. Set `RESTORE` to a **nonexistent** directory beneath the private
recovery parent. Use the approved, independently pinned verification key.

```sh
umask 077
ulimit -c 0
python3 tools/northstar-snapshot.py restore \
  --verify-key "$BACKUP_VERIFY_KEY" --identity "$AGE_IDENTITY" \
  "$BACKUP" "$RESTORE"
```

The tool authenticates the encrypted bytes before decryption, validates
the bounded JSON envelope and writes only known tables and numeric player
records. It retires every restored browser credential and recovery code
before first use. It also writes `sessions/revoke` with `all` to pause
admission. A failed run leaves the original untouched. Quarantine any
partial directory and use a new destination for the next attempt.

Keep the migration deadline at `0` and use a fresh service signing key.
An older archive cannot know which credentials were spent or revoked
after capture. Leave online play disabled until the service owner has
resolved that gap. Retain the revocation file through first startup.
Never re-enable a previous signing key or accept a player ID, display
name, local save or old code as proof of ownership. The emergency restore
can preserve directory and safety data while leaving players unable to
resume an online identity. Browser saves and local backups remain on
their devices.

During an authorized recovery exercise, have the matching release read
the isolated tables and regenerate disposable pack data from the pinned
external inputs. Compare aggregate counts to the checkpoint record and
confirm revoked credentials from disposable fixtures stay rejected.
Reapply later deletion, visibility and safety decisions before considering
public access. Keep reports and player identifiers out of exercise logs.
Record the actual recovery time, data loss, rejected credentials, gaps and
owner. A restore never promotes a volume or switches production traffic.

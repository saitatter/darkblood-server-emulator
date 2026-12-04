# Client hook and local address tables

The modular `steam_api.dll` hook (`client_hook/`) and some reverse-engineering tools need build-specific locations inside the proprietary `DarkBlood.exe` (Steam build 1.6.5#0, SHA-256 in [STATUS.md](STATUS.md)). Those addresses are not part of the public repository. Each machine keeps them in gitignored files:

| File | Used by | Contents |
| --- | --- | --- |
| `client_hook/addresses.local.h` | `client_hook/build.bat`, release workflow | `#define DB_...` values for every name used in `client_hook/patches/*.c` |
| `research/client_addresses.local.json` | `tools/codegen/extract_*.py`, `tools/reverse/opcode_xrefs.py` | `{"tool": {"key": "0x..."}}` tables, loaded by `tools/client_addresses.py` |
| `docs/LOCAL_NOTES.md` | people | Annotated findings, machine paths |

`client_hook/addresses.h` includes the local header and stops the build with a clear error when it is missing. The names describe what each location is (`DB_SKIP_LOGOS_BRANCH`, `DB_FN_USER_CLIENT`, ...), so the tracked patches stay readable without the values.

## Getting the values

Recover the locations from your own copy of the supported client with the reverse-engineering tools, or receive the local files from a maintainer privately. Never paste them into issues, pull requests, commits or public chats.

## Release builds

The release workflow writes `client_hook/addresses.local.h` from the repository secret `DARKBLOOD_HOOK_ADDRESSES` (the file's full text) before compiling the hook. A maintainer sets it once:

```powershell
gh secret set DARKBLOOD_HOOK_ADDRESSES < client_hook/addresses.local.h
```

Without the secret, the release workflow fails at the hook step with a message that names the missing secret.

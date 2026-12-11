"""Export the citadel ranking season rewards from the client's `dict/dungeonseason.lua`.

Writes assets/game/world/citadel_rank_rewards.tsv (rank, item, count) from
`DictLeague:LoadCitadelReward`.

Usage: python -I tools/reverse/export_citadel_rewards.py research/all_extracted/data/dict
"""
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(os.path.dirname(os.path.dirname(HERE)), "assets", "game", "world",
                   "citadel_rank_rewards.tsv")


def main(dict_dir):
    out = subprocess.run([sys.executable, "-I", os.path.join(HERE, "luadata.py"),
                          os.path.join(dict_dir, "dungeonseason.lua")], capture_output=True, check=True)
    rows = []
    for name, args in json.loads(out.stdout).get("__calls", []):
        if "LoadCitadelReward" not in name:
            continue
        for arg in args:
            if isinstance(arg, dict):
                for v in arg.values():
                    for item in v.get("RewardItem", {}).values():
                        rows.append((v["Rank"], item["1"], item["2"]))
    with open(OUT, "w", newline="\n") as f:
        f.write("rank\titem_code\tcount\n")
        for rank, item, count in sorted(rows):
            f.write(f"{rank}\t{item}\t{count}\n")
    print(f"{len(rows)} reward rows")


if __name__ == "__main__":
    main(sys.argv[1])

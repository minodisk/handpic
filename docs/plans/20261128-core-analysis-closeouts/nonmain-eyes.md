# Step 4 measurement: the eyes of the faces that are not the judged face

Measured on 2026-11-30 on Windows 11, release `handpic-cli` built locally
(`cargo build --release -p handpic-cli`) from the tree after Step 3
(`ALLFACES_VERSION` 3), the files on the local drive. Two sets:

- The first 300 ARW of `D:\photos\2026\2026-11-07` in sorted order
  (`_DSC1492.ARW` to `_DSC1791.ARW`, α7 V, every frame with a trusted AF
  point, a team sport), the set of Step 3.
- The 146 DNG of `D:\photos\2026\2026-02-01` (Leica M11-P, no AF point,
  posed groups).

## How the faces were drawn

One `handpic-cli allfaces <files> 1` per set (one thread, single run, no
timing taken from it) with an uncommitted, environment-gated scratch dump,
[nonmain-eyes-dump.patch](./nonmain-eyes-dump.patch): Step 3's
[candidates-dump.patch](./candidates-dump.patch) (one `JUDGED` line per file,
one `CAND` line per candidate meshed, with `HANDPIC_DUMP_CANDIDATES=1`)
extended with the frame's gate count on the `JUDGED` line (computed as pass
2 does: `af_gate_count` on an AF frame, `whole_gate_count` without one), the
candidate's index on its `CAND` line, and, with `HANDPIC_DUMP_CROPS=<dir>`,
one upright crop per candidate `allfaces::measured` accepted: the face box
(1.4 times its long side, a 256 px square) over the eye band through the
mesh's two eye centers (2.4 by 1.0 eye distances, 512 px wide), bilinear,
from the decoded preview the mesh ran on. To repeat it, `git apply` the
patch, build and set both variables; the dump goes to stderr.

Step 3's `after.dump` of the 300 ARW was reused for the readings. The rerun
over the same files, made for the gate counts and the pixels, gave the same
`CAND` and `JUDGED` values and the same `allfaces` counts row by row.

The outputs are outside the repository, in
`D:\Photos\tests\2026-11-30-nonmain-eyes\`: `1107.dump` / `1107.tsv` and
`0201.dump` / `0201.tsv` (the dumps and the `allfaces` output), `crops-1107\`
and `crops-0201\` (one `<file>_<candidate>.jpg` per accepted candidate),
`blind\` (the labeled crops under shuffled names), `key.tsv` (which crop
each blind name is and whether it was read closed), `sheets\` (the blind
crops four to a sheet, as they were looked at), `labels.tsv`, and the
scripts that drew, tiled and counted them (`draw.py`, `sheets.ps1`,
`analyze.py`).

Which faces were labeled: every non-judged face `measured` accepted and read
closed (EAR of the more closed eye at or under `eyes::EYES_CLOSED_EAR`,
0.137), 40 of them, and a seeded random draw of 100 of the 200 read open
(Python `random.Random(20261130).sample`), shuffled together with the same
generator so the reading was not visible while labeling. The judged face
itself is not in the draw; its eyes are pass 2's and were labeled in
[eyes-truth.md](../_archived/20261007-closed-eyes-detection/eyes-truth.md).

## Labels

The scheme of
[eyes-truth.md](../_archived/20261007-closed-eyes-detection/eyes-truth.md),
per eye, image-left first: `o` open (iris or pupil visible), `c` closed (no
iris or pupil, the lids meet or nearly; a look cast down so far that the lid
covers the iris counts), `u` unsure (too small, blurred, dark or half-lidded
to call), `x` no eye to judge (occluded, turned away, cut, or not a face). A
face is closed with a `c` eye and no `o` eye, open with an `o` eye and no
`c` eye, undecidable otherwise.

**All 140 labels are the agent's**, read from the sheets with no access to
the reading. **The user's review of the `closed` faces is pending**; it is
final, as in eyes-truth.

| Crop | Set | File | Gate | Long side | EAR | Presence | Read | Label | Face |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `109` | `2026-11-07` | `_DSC1495.ARW` | 7 | 69.1 | 0.2217 | 0.264 | open | `xo` | open |
| `110` | `2026-11-07` | `_DSC1496.ARW` | 7 | 64.0 | 0.0956 | 6.652 | closed | `xu` | undecidable |
| `139` | `2026-11-07` | `_DSC1496.ARW` | 7 | 65.8 | 0.3222 | -7.046 | open | `xu` | undecidable |
| `133` | `2026-11-07` | `_DSC1497.ARW` | 4 | 72.3 | 0.2955 | 23.090 | open | `oo` | open |
| `037` | `2026-11-07` | `_DSC1498.ARW` | 3 | 63.3 | 0.0374 | 21.452 | closed | `cc` | closed |
| `068` | `2026-11-07` | `_DSC1499.ARW` | 3 | 64.6 | 0.1310 | 19.276 | closed | `uu` | undecidable |
| `136` | `2026-11-07` | `_DSC1500.ARW` | 4 | 80.9 | 0.3387 | 12.485 | open | `oo` | open |
| `134` | `2026-11-07` | `_DSC1502.ARW` | 4 | 81.2 | 0.3369 | 13.323 | open | `oo` | open |
| `040` | `2026-11-07` | `_DSC1504.ARW` | 3 | 64.5 | 0.3141 | 13.735 | open | `oo` | open |
| `057` | `2026-11-07` | `_DSC1507.ARW` | 2 | 77.2 | 0.1849 | 12.522 | open | `uu` | undecidable |
| `001` | `2026-11-07` | `_DSC1508.ARW` | 4 | 78.5 | 0.1549 | -0.901 | open | `uu` | undecidable |
| `082` | `2026-11-07` | `_DSC1509.ARW` | 3 | 91.1 | 0.2585 | 24.802 | open | `oo` | open |
| `017` | `2026-11-07` | `_DSC1509.ARW` | 3 | 65.8 | 0.1243 | 11.165 | closed | `uu` | undecidable |
| `007` | `2026-11-07` | `_DSC1510.ARW` | 3 | 88.5 | 0.2744 | 24.744 | open | `oo` | open |
| `027` | `2026-11-07` | `_DSC1510.ARW` | 3 | 62.6 | 0.1566 | 7.155 | open | `uu` | undecidable |
| `015` | `2026-11-07` | `_DSC1511.ARW` | 4 | 101.1 | 0.1737 | -2.819 | open | `cc` | closed |
| `026` | `2026-11-07` | `_DSC1512.ARW` | 0 | 76.0 | 0.1845 | 25.313 | open | `oo` | open |
| `089` | `2026-11-07` | `_DSC1513.ARW` | 4 | 74.2 | 0.1234 | 22.566 | closed | `oo` | open |
| `093` | `2026-11-07` | `_DSC1514.ARW` | 4 | 82.5 | 0.3406 | 18.429 | open | `oo` | open |
| `024` | `2026-11-07` | `_DSC1514.ARW` | 4 | 71.9 | 0.1774 | 17.244 | open | `oo` | open |
| `071` | `2026-11-07` | `_DSC1515.ARW` | 2 | 68.6 | 0.2804 | 21.258 | open | `oo` | open |
| `080` | `2026-11-07` | `_DSC1525.ARW` | 5 | 70.4 | 0.2177 | -0.658 | open | `uu` | undecidable |
| `031` | `2026-11-07` | `_DSC1526.ARW` | 6 | 69.5 | 0.2039 | -9.215 | open | `uu` | undecidable |
| `090` | `2026-11-07` | `_DSC1527.ARW` | 0 | 67.7 | 0.2852 | -8.404 | open | `uu` | undecidable |
| `085` | `2026-11-07` | `_DSC1527.ARW` | 0 | 62.0 | 0.1983 | 4.322 | open | `uu` | undecidable |
| `113` | `2026-11-07` | `_DSC1528.ARW` | 0 | 61.3 | 0.3673 | -11.335 | open | `uu` | undecidable |
| `129` | `2026-11-07` | `_DSC1531.ARW` | 5 | 93.0 | 0.2856 | 20.354 | open | `oo` | open |
| `065` | `2026-11-07` | `_DSC1531.ARW` | 5 | 68.5 | 0.0610 | 10.705 | closed | `uu` | undecidable |
| `035` | `2026-11-07` | `_DSC1532.ARW` | 4 | 93.9 | 0.2922 | 20.486 | open | `oo` | open |
| `137` | `2026-11-07` | `_DSC1533.ARW` | 3 | 68.4 | 0.0966 | 18.732 | closed | `uu` | undecidable |
| `075` | `2026-11-07` | `_DSC1534.ARW` | 3 | 67.5 | 0.1127 | 19.211 | closed | `uu` | undecidable |
| `088` | `2026-11-07` | `_DSC1537.ARW` | 3 | 79.9 | 0.2962 | 0.497 | open | `uu` | undecidable |
| `119` | `2026-11-07` | `_DSC1538.ARW` | 3 | 69.4 | 0.2086 | 14.775 | open | `uu` | undecidable |
| `051` | `2026-11-07` | `_DSC1551.ARW` | 4 | 84.2 | 0.1713 | 4.969 | open | `uu` | undecidable |
| `092` | `2026-11-07` | `_DSC1552.ARW` | 5 | 113.2 | 0.1929 | -1.478 | open | `uu` | undecidable |
| `108` | `2026-11-07` | `_DSC1556.ARW` | 2 | 70.6 | 0.2529 | 19.543 | open | `oo` | open |
| `070` | `2026-11-07` | `_DSC1557.ARW` | 2 | 68.9 | 0.2745 | 20.257 | open | `oo` | open |
| `074` | `2026-11-07` | `_DSC1563.ARW` | 2 | 75.9 | 0.1996 | 24.166 | open | `oo` | open |
| `072` | `2026-11-07` | `_DSC1564.ARW` | 2 | 79.4 | 0.0651 | 23.483 | closed | `cc` | closed |
| `030` | `2026-11-07` | `_DSC1565.ARW` | 3 | 80.0 | 0.0982 | 26.048 | closed | `cc` | closed |
| `125` | `2026-11-07` | `_DSC1566.ARW` | 3 | 82.2 | 0.0970 | 23.185 | closed | `cc` | closed |
| `100` | `2026-11-07` | `_DSC1569.ARW` | 3 | 88.5 | 0.0803 | 19.170 | closed | `cc` | closed |
| `022` | `2026-11-07` | `_DSC1584.ARW` | 4 | 79.6 | 0.1476 | 18.930 | open | `oo` | open |
| `135` | `2026-11-07` | `_DSC1585.ARW` | 3 | 94.0 | 0.2935 | 11.104 | open | `oo` | open |
| `087` | `2026-11-07` | `_DSC1593.ARW` | 2 | 61.8 | 0.1408 | 16.255 | open | `oo` | open |
| `000` | `2026-11-07` | `_DSC1594.ARW` | 1 | 60.7 | 0.1155 | 14.788 | closed | `oo` | open |
| `018` | `2026-11-07` | `_DSC1595.ARW` | 4 | 65.2 | 0.1004 | 17.645 | closed | `cc` | closed |
| `050` | `2026-11-07` | `_DSC1596.ARW` | 4 | 63.6 | 0.1284 | 22.776 | closed | `cc` | closed |
| `049` | `2026-11-07` | `_DSC1609.ARW` | 6 | 86.4 | 0.3205 | 15.764 | open | `oo` | open |
| `029` | `2026-11-07` | `_DSC1610.ARW` | 5 | 71.2 | 0.3147 | 8.720 | open | `oo` | open |
| `120` | `2026-11-07` | `_DSC1615.ARW` | 5 | 63.8 | 0.2058 | 21.099 | open | `uu` | undecidable |
| `091` | `2026-11-07` | `_DSC1616.ARW` | 5 | 65.5 | 0.1526 | 18.413 | open | `uu` | undecidable |
| `003` | `2026-11-07` | `_DSC1633.ARW` | 1 | 63.9 | 0.1403 | 18.263 | open | `oo` | open |
| `045` | `2026-11-07` | `_DSC1634.ARW` | 5 | 64.7 | 0.0447 | 15.663 | closed | `uu` | undecidable |
| `084` | `2026-11-07` | `_DSC1635.ARW` | 8 | 64.4 | 0.0906 | 15.488 | closed | `uu` | undecidable |
| `002` | `2026-11-07` | `_DSC1636.ARW` | 5 | 66.7 | 0.0712 | 14.779 | closed | `uu` | undecidable |
| `010` | `2026-11-07` | `_DSC1637.ARW` | 2 | 66.2 | 0.0969 | 19.658 | closed | `cc` | closed |
| `096` | `2026-11-07` | `_DSC1638.ARW` | 2 | 68.2 | 0.0933 | 14.721 | closed | `cc` | closed |
| `034` | `2026-11-07` | `_DSC1639.ARW` | 2 | 60.4 | 0.0733 | 18.492 | closed | `cc` | closed |
| `112` | `2026-11-07` | `_DSC1641.ARW` | 3 | 86.0 | 0.2154 | 11.110 | open | `oo` | open |
| `056` | `2026-11-07` | `_DSC1643.ARW` | 3 | 93.1 | 0.3389 | 15.013 | open | `oo` | open |
| `042` | `2026-11-07` | `_DSC1644.ARW` | 3 | 106.8 | 0.1110 | 11.506 | closed | `cc` | closed |
| `132` | `2026-11-07` | `_DSC1645.ARW` | 3 | 93.7 | 0.2458 | -1.046 | open | `oo` | open |
| `028` | `2026-11-07` | `_DSC1664.ARW` | 2 | 62.5 | 0.1034 | 15.373 | closed | `cx` | closed |
| `127` | `2026-11-07` | `_DSC1672.ARW` | 4 | 69.4 | 0.1377 | 18.956 | open | `uu` | undecidable |
| `128` | `2026-11-07` | `_DSC1673.ARW` | 4 | 69.9 | 0.1554 | 21.721 | open | `uu` | undecidable |
| `081` | `2026-11-07` | `_DSC1674.ARW` | 4 | 71.5 | 0.1499 | 24.455 | open | `oo` | open |
| `095` | `2026-11-07` | `_DSC1675.ARW` | 3 | 67.7 | 0.2972 | 22.844 | open | `oo` | open |
| `123` | `2026-11-07` | `_DSC1676.ARW` | 3 | 67.6 | 0.2168 | 24.508 | open | `oo` | open |
| `005` | `2026-11-07` | `_DSC1676.ARW` | 3 | 62.3 | 0.3362 | 22.872 | open | `oo` | open |
| `098` | `2026-11-07` | `_DSC1677.ARW` | 5 | 63.8 | 0.2094 | 24.326 | open | `oo` | open |
| `086` | `2026-11-07` | `_DSC1680.ARW` | 6 | 64.3 | 0.3148 | 25.553 | open | `oo` | open |
| `102` | `2026-11-07` | `_DSC1681.ARW` | 5 | 73.8 | 0.3401 | 18.689 | open | `oo` | open |
| `033` | `2026-11-07` | `_DSC1683.ARW` | 4 | 87.2 | 0.1412 | 12.077 | open | `oo` | open |
| `067` | `2026-11-07` | `_DSC1683.ARW` | 4 | 63.6 | 0.0627 | 28.100 | closed | `cc` | closed |
| `025` | `2026-11-07` | `_DSC1684.ARW` | 3 | 78.7 | 0.2069 | 6.675 | open | `oo` | open |
| `063` | `2026-11-07` | `_DSC1684.ARW` | 3 | 66.5 | 0.2745 | 25.954 | open | `oo` | open |
| `079` | `2026-11-07` | `_DSC1685.ARW` | 4 | 66.2 | 0.0402 | 22.940 | closed | `cc` | closed |
| `115` | `2026-11-07` | `_DSC1686.ARW` | 4 | 73.3 | 0.2532 | 8.692 | open | `oo` | open |
| `118` | `2026-11-07` | `_DSC1686.ARW` | 4 | 67.2 | 0.2461 | 21.457 | open | `uu` | undecidable |
| `094` | `2026-11-07` | `_DSC1687.ARW` | 4 | 68.3 | 0.0611 | 16.624 | closed | `cc` | closed |
| `131` | `2026-11-07` | `_DSC1704.ARW` | 3 | 60.7 | 0.1650 | 21.342 | open | `oo` | open |
| `039` | `2026-11-07` | `_DSC1713.ARW` | 5 | 60.6 | 0.1970 | 18.689 | open | `oo` | open |
| `076` | `2026-11-07` | `_DSC1713.ARW` | 5 | 60.6 | 0.2831 | 13.292 | open | `oo` | open |
| `011` | `2026-11-07` | `_DSC1729.ARW` | 3 | 64.1 | 0.3531 | 21.320 | open | `oo` | open |
| `105` | `2026-11-07` | `_DSC1730.ARW` | 3 | 69.6 | 0.3783 | 25.649 | open | `oo` | open |
| `077` | `2026-11-07` | `_DSC1738.ARW` | 3 | 60.6 | 0.0493 | 18.805 | closed | `cc` | closed |
| `078` | `2026-11-07` | `_DSC1744.ARW` | 2 | 108.8 | 0.0961 | 14.344 | closed | `cc` | closed |
| `048` | `2026-11-07` | `_DSC1745.ARW` | 2 | 115.5 | 0.3631 | 18.784 | open | `oo` | open |
| `046` | `2026-11-07` | `_DSC1746.ARW` | 2 | 105.7 | 0.2503 | 24.947 | open | `oo` | open |
| `004` | `2026-11-07` | `_DSC1747.ARW` | 3 | 104.6 | 0.1021 | 23.542 | closed | `cc` | closed |
| `122` | `2026-11-07` | `_DSC1749.ARW` | 4 | 87.3 | 0.3287 | 29.502 | open | `oo` | open |
| `066` | `2026-11-07` | `_DSC1749.ARW` | 4 | 66.0 | 0.0810 | 15.129 | closed | `uu` | undecidable |
| `058` | `2026-11-07` | `_DSC1750.ARW` | 3 | 87.0 | 0.3000 | 18.459 | open | `oo` | open |
| `036` | `2026-11-07` | `_DSC1752.ARW` | 6 | 74.3 | 0.3285 | 19.704 | open | `oo` | open |
| `073` | `2026-11-07` | `_DSC1753.ARW` | 5 | 70.3 | 0.3149 | 29.535 | open | `oo` | open |
| `138` | `2026-11-07` | `_DSC1754.ARW` | 4 | 74.4 | 0.3527 | 20.473 | open | `oo` | open |
| `013` | `2026-11-07` | `_DSC1755.ARW` | 5 | 77.4 | 0.2712 | 15.291 | open | `oo` | open |
| `097` | `2026-11-07` | `_DSC1755.ARW` | 5 | 69.8 | 0.2845 | 19.607 | open | `oo` | open |
| `107` | `2026-11-07` | `_DSC1756.ARW` | 3 | 78.3 | 0.2664 | 19.659 | open | `oo` | open |
| `054` | `2026-11-07` | `_DSC1756.ARW` | 3 | 72.1 | 0.2809 | 20.541 | open | `oo` | open |
| `032` | `2026-11-07` | `_DSC1757.ARW` | 4 | 76.9 | 0.2669 | 20.244 | open | `oo` | open |
| `069` | `2026-11-07` | `_DSC1758.ARW` | 4 | 76.6 | 0.2284 | 14.508 | open | `oo` | open |
| `124` | `2026-11-07` | `_DSC1758.ARW` | 4 | 76.6 | 0.1909 | 20.050 | open | `oo` | open |
| `099` | `2026-11-07` | `_DSC1760.ARW` | 3 | 79.9 | 0.1461 | 14.238 | open | `uu` | undecidable |
| `060` | `2026-11-07` | `_DSC1761.ARW` | 4 | 80.2 | 0.0825 | 8.074 | closed | `uu` | undecidable |
| `053` | `2026-11-07` | `_DSC1761.ARW` | 4 | 87.2 | 0.0970 | 7.645 | closed | `uu` | undecidable |
| `052` | `2026-11-07` | `_DSC1766.ARW` | 2 | 62.0 | 0.2200 | 18.203 | open | `oo` | open |
| `038` | `2026-11-07` | `_DSC1767.ARW` | 2 | 64.4 | 0.2409 | 18.122 | open | `oo` | open |
| `103` | `2026-11-07` | `_DSC1770.ARW` | 3 | 77.5 | 0.3457 | 18.259 | open | `oo` | open |
| `104` | `2026-11-07` | `_DSC1772.ARW` | 2 | 75.0 | 0.2939 | 22.485 | open | `oo` | open |
| `023` | `2026-11-07` | `_DSC1781.ARW` | 4 | 61.4 | 0.3828 | 17.254 | open | `oo` | open |
| `014` | `2026-11-07` | `_DSC1786.ARW` | 4 | 68.7 | 0.0277 | 20.021 | closed | `cc` | closed |
| `021` | `2026-11-07` | `_DSC1786.ARW` | 4 | 62.6 | 0.3201 | 29.854 | open | `oo` | open |
| `130` | `2026-11-07` | `_DSC1787.ARW` | 3 | 71.6 | 0.3209 | 20.965 | open | `oo` | open |
| `126` | `2026-11-07` | `_DSC1790.ARW` | 3 | 64.4 | 0.3416 | 29.542 | open | `oo` | open |
| `114` | `2026-02-01` | `L1005146.DNG` | 2 | 86.2 | 0.2435 | 21.196 | open | `uu` | undecidable |
| `117` | `2026-02-01` | `L1005155.DNG` | 4 | 86.2 | 0.2542 | 14.444 | open | `oo` | open |
| `116` | `2026-02-01` | `L1005155.DNG` | 4 | 87.7 | 0.1713 | 20.915 | open | `oo` | open |
| `111` | `2026-02-01` | `L1005155.DNG` | 4 | 86.1 | 0.2518 | 19.594 | open | `oo` | open |
| `016` | `2026-02-01` | `L1005161.DNG` | 7 | 83.5 | 0.0619 | 21.104 | closed | `cc` | closed |
| `062` | `2026-02-01` | `L1005161.DNG` | 7 | 82.5 | 0.3226 | 21.062 | open | `oo` | open |
| `009` | `2026-02-01` | `L1005164.DNG` | 3 | 93.4 | 0.2568 | 16.822 | open | `oo` | open |
| `083` | `2026-02-01` | `L1005172.DNG` | 7 | 94.6 | 0.0860 | 20.552 | closed | `cc` | closed |
| `064` | `2026-02-01` | `L1005173.DNG` | 5 | 92.2 | 0.2625 | 22.297 | open | `oo` | open |
| `041` | `2026-02-01` | `L1005173.DNG` | 5 | 87.2 | 0.3468 | 22.964 | open | `oo` | open |
| `008` | `2026-02-01` | `L1005175.DNG` | 4 | 86.1 | 0.2746 | 16.086 | open | `oo` | open |
| `019` | `2026-02-01` | `L1005175.DNG` | 4 | 84.6 | 0.2161 | 23.364 | open | `oo` | open |
| `043` | `2026-02-01` | `L1005178.DNG` | 2 | 91.0 | 0.3210 | 22.299 | open | `oo` | open |
| `012` | `2026-02-01` | `L1005215.DNG` | 3 | 91.3 | 0.2392 | 18.378 | open | `oo` | open |
| `006` | `2026-02-01` | `L1005215.DNG` | 3 | 85.1 | 0.3211 | 23.346 | open | `oo` | open |
| `020` | `2026-02-01` | `L1005240.DNG` | 3 | 178.0 | 0.1516 | 16.737 | open | `cc` | closed |
| `055` | `2026-02-01` | `L1005246.DNG` | 2 | 107.1 | 0.2500 | 18.978 | open | `oo` | open |
| `044` | `2026-02-01` | `L1005563.DNG` | 2 | 352.7 | 0.1008 | -3.080 | closed | `cc` | closed |
| `061` | `2026-02-01` | `L1005575.DNG` | 2 | 204.1 | 0.1410 | 19.325 | open | `cc` | closed |
| `059` | `2026-02-01` | `L1005579.DNG` | 2 | 169.8 | 0.1082 | 11.377 | closed | `cc` | closed |
| `106` | `2026-02-01` | `L1005643.DNG` | 4 | 200.4 | 0.0434 | 20.239 | closed | `cc` | closed |
| `101` | `2026-02-01` | `L1005643.DNG` | 4 | 161.2 | 0.2555 | 17.371 | open | `oo` | open |
| `047` | `2026-02-01` | `L1005705.DNG` | 4 | 70.3 | 0.1257 | 17.120 | closed | `cc` | closed |
| `121` | `2026-02-01` | `L1005758.DNG` | 3 | 149.3 | 0.0209 | 11.791 | closed | `cc` | closed |

"Gate" is the frame's gate count, "Long side" the candidate's box long side
in stored preview px, "Presence" the mesh's presence logit, "Read" closed or
open by `EYES_CLOSED_EAR`.

## The closed readings, by face size

The accepted non-judged faces: 240, 202 on the ARW set and 38 on the DNG
set. 40 were read closed (33 ARW, 7 DNG), 200 open.

| Long side | Accepted | Read closed | Of those: closed / open / undecidable | Precision (decidable) | Read open, labeled (of all) | Of those: closed / open / undecidable | Labeled-closed read closed (estimate) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 60 to 80 px | 155 | 26 | 14 / 2 / 10 | 14 / 16 (0.88) | 63 of 129 | 0 / 46 / 17 | 14 of about 14 (1.00) |
| 80 to 120 px | 73 | 10 | 8 / 0 / 2 | 8 / 8 (1.00) | 34 of 63 | 1 / 30 / 3 | 8 of about 10 (0.81) |
| 120 px and more | 12 | 4 | 4 / 0 / 0 | 4 / 4 (1.00) | 3 of 8 | 2 / 1 / 0 | 4 of about 9 (0.43) |
| All | 240 | 40 | 26 / 2 / 12 | 26 / 28 (0.93) | 100 of 200 | 3 / 77 / 20 | 26 of about 32 (0.81) |

- Precision of a `closed` reading: 26 of the 28 decidable faces read closed
  were closed (0.93); counting the 12 undecidable ones as wrong, 26 of 40
  (0.65). The undecidable ones are 60 to 120 px faces of the ARW set,
  blurred by motion or depth of field, whose eye band shows no lids to
  call. The two open faces read closed are on `_DSC1594` (a boy facing the
  camera, EAR 0.116) and `_DSC1513` (EAR 0.123), both 60 to 80 px.
- Share of labeled-closed faces read closed: the 100 labeled open readings
  hold 3 closed faces, so the 200 open readings hold about 6 (scaled per
  size band by how many of the band's open readings were drawn); 26 of
  about 32 closed faces were read closed (0.81). Two of the three misses
  are the DNG set's largest (178 and 204 px, a child in a hat looking down
  and a laugh with the eyes shut, EAR 0.152 and 0.141, just over the cut); the third is a 101 px
  ARW face looking down (EAR 0.174). The samples are small: read the
  counts, not the ratios.
- By set: the ARW set's 33 closed readings were 19 closed, 2 open and 12
  undecidable; the DNG set's 7 were all closed.
- Accepted candidates that are not faces: none of the 140 looked at (the
  100 open readings not drawn were not looked at). Step 3's 0.8 floor on AF
  frames is what keeps the jersey numbers, the ball and the hand out; on
  the DNG set every candidate looked at was a face, as in the
  candidates-floor measurement.

## Per frame: the closed count from a non-judged face alone

A frame "gets a closed count from a non-judged face alone" when its judged
face is not read closed (no EAR, or above `EYES_CLOSED_EAR`) and at least
one accepted non-judged face is. These are the frames that gain the strip's
closed-eyes mark and `Anyone closed` from pass 3, since a closed judged face
already marks the frame from pass 2. A frame is true when one of those
faces is labeled closed, false when none is closed and one is open, and
undecidable when all are undecidable.

| Gate count | Set | Frames | True | False | Undecidable |
| --- | --- | --- | --- | --- | --- |
| 2 to 4 | `2026-11-07` | 21 | 16 | 0 | 5 |
| 2 to 4 | `2026-02-01` | 4 | 4 | 0 | 0 |
| 2 to 4 | both | 25 | 20 | 0 | 5 |
| 5 or more | `2026-11-07` | 5 | 0 | 0 | 5 |
| 5 or more | `2026-02-01` | 1 | 1 | 0 | 0 |
| 1 (no pass 3 in the app) | `2026-11-07` | 1 | 0 | 1 | 0 |

The undecidable frames at gate 2 to 4 are `_DSC1499`, `_DSC1509`,
`_DSC1533`, `_DSC1534` and `_DSC1749`; at gate 5 or more `_DSC1496`,
`_DSC1531`, `_DSC1634`, `_DSC1635` and `_DSC1636`. The one false frame,
`_DSC1594`, is at gate 1: its judged face is a 26x19 px face near the AF
point and the 60 px boy read closed is outside the gate's size band, so
pass 3 never runs on it in the app.

The stop rule (Trade-offs 11) is more than half of the frames at gate 2 to
4 whose closed count comes from a non-judged face alone being false. None
of the 25 is false; counting the 5 undecidable ones as false gives 5 of 25.
The rule does not stop the step, so `group::DEFAULT` goes to 2.

## Frames at each gate count

| Set | Frames | Gate 0 | Gate 1 | Gate 2 to 4 | Gate 2 or more | Gate 5 or more |
| --- | --- | --- | --- | --- | --- | --- |
| `2026-11-07` | 300 | 4 | 44 | 215 | 252 | 37 |
| `2026-02-01` | 146 | 74 | 35 | 34 | 37 | 3 |

At the new default pass 3 runs on 252 of the 300 ARW frames instead of 37,
and on 37 of the 146 DNG frames instead of 3. Not timed here.

Frames at gate 1 (what Trade-offs 9's option A leaves out) with a `judged`
count of 2 or more: none on either set. On the ARW set the 44 gate 1 frames
count 0 (32) or 1 (12) judged faces; on the DNG set all 35 count 1. Three
ARW frames at gate 0 (no judged face near the AF point) count 2 judged
faces; the app never runs pass 3 at gate 0 (Step 2).

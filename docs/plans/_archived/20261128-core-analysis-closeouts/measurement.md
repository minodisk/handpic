# Step 3 measurement: the candidates of AF frames

Measured on 2026-11-30 on Windows 11, release `handpic-cli` built locally
(`cargo build --release -p handpic-cli`), the files on the local drive. The
set is the first 300 ARW of `D:\photos\2026\2026-11-07` in sorted order
(`_DSC1492.ARW` to `_DSC1791.ARW`, α7 V, every frame with a trusted AF
point), the set of
[the candidates-floor measurement](../_archived/20261128-candidates-floor/measurement.md).

Two runs, each a single `handpic-cli allfaces <the 300 files> 1` (one
thread, no repeat), with an uncommitted, environment-gated scratch dump
(`HANDPIC_DUMP_CANDIDATES=1`) in `scan::other_faces` and
`scan::extract_face_counts_unless`:

1. The current behavior (`ALLFACES_VERSION` 2, candidates from 0.6 on
   every frame), before any change. Both options were evaluated offline
   from its dump.
2. The final build (`ALLFACES_VERSION` 3), to confirm.

The dump writes one `JUDGED` line per file (the judged face's box and
score, its EAR and full-size eye sharpness) and one `CAND` line per
candidate meshed: the file, whether it has an AF point, the box (stored
preview px, `x,y,wxh`), the score, the box long side, the long side over
the judged face's, the mesh's presence logit, its eye offset, the EAR of
its more closed eye, whether `allfaces::measured` accepted it, closed or
not by `eyes::EYES_CLOSED_EAR` (accepted ones only) and its full-size eye
sharpness (accepted ones only). The scratch change is kept as
[candidates-dump.patch](./candidates-dump.patch), made against the final
code (`git apply` it, build, set the variable; it prints to stderr). The
dumps and the `allfaces` output of both runs, with the file list, are kept
outside the repository in `D:\Photos\tests\2026-11-30-allfaces-candidates\`
(`before.dump`, `before.tsv`, `after.dump`, `after.tsv`, `files.txt`) for
Step 4. No timing is taken from these runs (a shared host).

The run's totals before the change, 364 judged / 63 closed / 117 soft,
equal the candidates-floor measurement's "after", and its 13 accepted
candidates under 0.8 are the 13 faces that measurement looked at, so the
labels below are that measurement's (each crop looked at then).

## Every candidate scoring 0.6 to 0.8

84 candidates on 73 frames, 13 accepted by `measured`. "Band" is whether
the box long side is within `GATE_MIN_SIZE` to `GATE_MAX_SIZE` (0.5 to 2.0)
of the judged face's; four frames (`_DSC1512`, `_DSC1527`, `_DSC1528`,
`_DSC1549`) had no judged face, where no band applies (Decisions). Every
frame has a trusted AF point.

| File | Box | Score | Long side | Over judged | Band | Accepted | Label |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `_DSC1494.ARW` | 919,389,45x61 | 0.775 | 61.0 | 0.871 | in | no |  |
| `_DSC1495.ARW` | 1075,364,48x73 | 0.759 | 72.5 | 0.958 | in | no |  |
| `_DSC1495.ARW` | 992,358,49x68 | 0.785 | 68.0 | 0.899 | in | no |  |
| `_DSC1496.ARW` | 978,362,49x63 | 0.785 | 63.3 | 0.824 | in | no |  |
| `_DSC1497.ARW` | 782,254,52x71 | 0.695 | 70.8 | 0.911 | in | no |  |
| `_DSC1497.ARW` | 1072,345,50x67 | 0.742 | 66.6 | 0.858 | in | no |  |
| `_DSC1498.ARW` | 814,251,47x65 | 0.760 | 65.3 | 0.899 | in | no |  |
| `_DSC1499.ARW` | 796,237,50x70 | 0.751 | 70.0 | 0.928 | in | no |  |
| `_DSC1499.ARW` | 1128,352,50x65 | 0.672 | 65.3 | 0.866 | in | no |  |
| `_DSC1501.ARW` | 126,277,53x63 | 0.747 | 63.0 | 0.805 | in | yes | undecidable |
| `_DSC1502.ARW` | 130,276,49x61 | 0.713 | 61.1 | 0.737 | in | no |  |
| `_DSC1507.ARW` | 846,644,61x49 | 0.739 | 61.5 | 0.707 | in | no |  |
| `_DSC1509.ARW` | 843,572,70x57 | 0.735 | 69.7 | 0.614 | in | no |  |
| `_DSC1512.ARW` | 770,7,111x59 | 0.746 | 110.7 | - | no band (no judged face) | no |  |
| `_DSC1512.ARW` | 818,501,82x77 | 0.700 | 81.8 | - | no band (no judged face) | no |  |
| `_DSC1513.ARW` | 800,94,90x62 | 0.795 | 90.0 | 1.457 | in | no |  |
| `_DSC1514.ARW` | 801,219,83x60 | 0.692 | 82.5 | 1.397 | in | yes | real |
| `_DSC1525.ARW` | 811,202,65x47 | 0.605 | 64.6 | 1.101 | in | no |  |
| `_DSC1527.ARW` | 769,167,83x58 | 0.767 | 82.8 | - | no band (no judged face) | no |  |
| `_DSC1528.ARW` | 769,163,70x53 | 0.785 | 69.9 | - | no band (no judged face) | no |  |
| `_DSC1536.ARW` | 825,576,68x51 | 0.761 | 68.1 | 0.647 | in | no |  |
| `_DSC1537.ARW` | 813,582,71x57 | 0.767 | 71.0 | 0.726 | in | no |  |
| `_DSC1538.ARW` | 815,1029,66x50 | 0.769 | 66.2 | 0.660 | in | no |  |
| `_DSC1543.ARW` | 749,824,79x55 | 0.639 | 79.1 | 0.904 | in | no |  |
| `_DSC1543.ARW` | 779,730,67x48 | 0.671 | 67.3 | 0.769 | in | no |  |
| `_DSC1544.ARW` | 748,804,65x50 | 0.687 | 65.3 | 0.745 | in | yes | not a face (ear) |
| `_DSC1546.ARW` | 754,875,87x63 | 0.773 | 87.2 | 1.765 | in | no |  |
| `_DSC1546.ARW` | 751,910,67x49 | 0.607 | 66.7 | 1.349 | in | no |  |
| `_DSC1547.ARW` | 792,900,85x59 | 0.779 | 85.3 | 1.605 | in | no |  |
| `_DSC1547.ARW` | 846,585,69x55 | 0.759 | 69.3 | 1.303 | in | no |  |
| `_DSC1548.ARW` | 785,911,82x53 | 0.763 | 82.5 | 1.707 | in | no |  |
| `_DSC1549.ARW` | 724,1000,89x61 | 0.786 | 89.2 | - | no band (no judged face) | no |  |
| `_DSC1552.ARW` | 744,788,82x63 | 0.731 | 81.6 | 0.726 | in | no |  |
| `_DSC1564.ARW` | 776,365,68x49 | 0.709 | 67.5 | 0.864 | in | no |  |
| `_DSC1583.ARW` | 561,197,66x57 | 0.767 | 65.8 | 0.731 | in | no |  |
| `_DSC1586.ARW` | 468,182,78x62 | 0.657 | 78.3 | 0.885 | in | no |  |
| `_DSC1594.ARW` | 673,755,61x45 | 0.702 | 61.2 | 2.369 | out | no |  |
| `_DSC1603.ARW` | 722,482,71x56 | 0.633 | 70.6 | 1.155 | in | no |  |
| `_DSC1609.ARW` | 466,907,123x91 | 0.779 | 123.1 | 2.257 | out | no |  |
| `_DSC1609.ARW` | 674,873,100x64 | 0.726 | 100.4 | 1.841 | in | no |  |
| `_DSC1618.ARW` | 1000,188,61x47 | 0.757 | 60.9 | 1.089 | in | no |  |
| `_DSC1619.ARW` | 984,153,63x49 | 0.775 | 63.4 | 1.360 | in | no |  |
| `_DSC1627.ARW` | 765,645,67x52 | 0.674 | 67.3 | 2.078 | out | yes | not a face (jersey) |
| `_DSC1634.ARW` | 673,1030,66x50 | 0.744 | 65.7 | 1.498 | in | no |  |
| `_DSC1635.ARW` | 671,991,70x56 | 0.723 | 69.8 | 1.564 | in | no |  |
| `_DSC1636.ARW` | 648,948,65x54 | 0.668 | 65.4 | 1.406 | in | no |  |
| `_DSC1636.ARW` | 658,451,63x51 | 0.774 | 62.9 | 1.353 | in | no |  |
| `_DSC1644.ARW` | 897,468,67x55 | 0.695 | 67.4 | 0.691 | in | yes | not a face (jersey) |
| `_DSC1648.ARW` | 762,431,89x60 | 0.792 | 88.9 | 1.126 | in | no |  |
| `_DSC1649.ARW` | 776,453,65x49 | 0.643 | 65.1 | 0.782 | in | no |  |
| `_DSC1653.ARW` | 822,908,69x55 | 0.686 | 69.3 | 0.970 | in | yes | not a face (jersey) |
| `_DSC1654.ARW` | 823,497,62x46 | 0.710 | 62.0 | 0.897 | in | no |  |
| `_DSC1672.ARW` | 824,102,69x49 | 0.771 | 68.8 | 1.034 | in | no |  |
| `_DSC1672.ARW` | 730,610,64x49 | 0.678 | 63.6 | 0.956 | in | no |  |
| `_DSC1673.ARW` | 807,102,86x64 | 0.646 | 86.1 | 1.003 | in | no |  |
| `_DSC1673.ARW` | 730,596,60x47 | 0.664 | 60.2 | 0.701 | in | no |  |
| `_DSC1674.ARW` | 785,145,63x46 | 0.771 | 63.2 | 0.921 | in | no |  |
| `_DSC1675.ARW` | 750,566,71x47 | 0.673 | 70.9 | 1.128 | in | no |  |
| `_DSC1676.ARW` | 759,192,61x48 | 0.750 | 61.2 | 0.774 | in | yes | real |
| `_DSC1677.ARW` | 751,417,66x53 | 0.790 | 66.3 | 0.944 | in | yes | real |
| `_DSC1679.ARW` | 747,332,66x53 | 0.745 | 66.5 | 0.880 | in | no |  |
| `_DSC1685.ARW` | 743,182,67x50 | 0.796 | 66.6 | 0.854 | in | yes | real |
| `_DSC1699.ARW` | 755,260,61x40 | 0.791 | 60.5 | 1.344 | in | no |  |
| `_DSC1700.ARW` | 749,129,72x52 | 0.769 | 71.5 | 1.420 | in | no |  |
| `_DSC1712.ARW` | 710,110,61x47 | 0.768 | 60.7 | 4.007 | out | no |  |
| `_DSC1726.ARW` | 675,72,61x44 | 0.712 | 61.5 | 1.108 | in | no |  |
| `_DSC1728.ARW` | 914,270,62x50 | 0.786 | 61.5 | 1.471 | in | no |  |
| `_DSC1751.ARW` | 1014,540,63x58 | 0.775 | 62.6 | 0.799 | in | yes | real |
| `_DSC1752.ARW` | 810,973,63x47 | 0.691 | 63.2 | 0.889 | in | no |  |
| `_DSC1754.ARW` | 806,591,74x65 | 0.751 | 74.3 | 1.073 | in | yes | real |
| `_DSC1755.ARW` | 836,466,73x62 | 0.612 | 72.6 | 1.067 | in | no |  |
| `_DSC1756.ARW` | 656,851,82x60 | 0.686 | 81.7 | 1.067 | in | no |  |
| `_DSC1758.ARW` | 653,892,85x61 | 0.637 | 84.9 | 1.146 | in | no |  |
| `_DSC1760.ARW` | 657,952,89x63 | 0.757 | 88.9 | 1.133 | in | no |  |
| `_DSC1761.ARW` | 627,971,102x68 | 0.733 | 101.9 | 1.315 | in | no |  |
| `_DSC1762.ARW` | 766,367,71x54 | 0.626 | 70.8 | 0.991 | in | no |  |
| `_DSC1763.ARW` | 788,303,67x53 | 0.687 | 66.9 | 1.113 | in | no |  |
| `_DSC1764.ARW` | 794,266,61x50 | 0.767 | 61.3 | 1.000 | in | no |  |
| `_DSC1769.ARW` | 826,449,63x49 | 0.782 | 63.1 | 0.809 | in | no |  |
| `_DSC1771.ARW` | 1338,536,79x73 | 0.603 | 79.1 | 1.064 | in | yes | not a face (ball) |
| `_DSC1772.ARW` | 902,661,62x46 | 0.752 | 61.7 | 0.907 | in | yes | not a face (hand) |
| `_DSC1777.ARW` | 819,343,60x50 | 0.656 | 60.0 | 0.921 | in | no |  |
| `_DSC1778.ARW` | 746,882,63x48 | 0.689 | 62.6 | 0.930 | in | no |  |
| `_DSC1780.ARW` | 728,981,64x47 | 0.723 | 63.6 | 1.126 | in | no |  |

The 302 candidates at 0.8 or more were the same in both runs (same box,
score, mesh values and acceptance).

## The options on the 13 accepted faces

| Face | Score | Over judged | Size band | Floor 0.70 | Floor 0.76 | Floor 0.80 (fallback) |
| --- | --- | --- | --- | --- | --- | --- |
| `_DSC1544` ear, not a face | 0.687 | 0.745 | kept | dropped | dropped | dropped |
| `_DSC1627` jersey, not a face | 0.674 | 2.078 | dropped | dropped | dropped | dropped |
| `_DSC1644` jersey, not a face | 0.695 | 0.691 | kept | dropped | dropped | dropped |
| `_DSC1653` jersey, not a face | 0.686 | 0.970 | kept | dropped | dropped | dropped |
| `_DSC1771` ball, not a face | 0.603 | 1.064 | kept | dropped | dropped | dropped |
| `_DSC1772` hand, not a face | 0.752 | 0.907 | kept | kept | dropped | dropped |
| `_DSC1501` undecidable | 0.747 | 0.805 | kept | kept | dropped | dropped |
| `_DSC1514` real | 0.692 | 1.397 | kept | dropped | dropped | dropped |
| `_DSC1676` real | 0.750 | 0.774 | kept | kept | dropped | dropped |
| `_DSC1677` real | 0.790 | 0.944 | kept | kept | kept | dropped |
| `_DSC1685` real | 0.796 | 0.854 | kept | kept | kept | dropped |
| `_DSC1751` real | 0.775 | 0.799 | kept | kept | kept | dropped |
| `_DSC1754` real | 0.751 | 1.073 | kept | kept | dropped | dropped |

| Option | Non-faces dropped (of 6) | Undecidable dropped (of 1) | Real faces lost (of 6) | Meshes of the 84 no longer run |
| --- | --- | --- | --- | --- |
| Size band | 1 | 0 | 0 | 4 |
| Floor 0.70 | 5 | 0 | 1 | 28 |
| Floor 0.76 | 6 | 1 | 3 | 54 |
| Floor 0.80 (fallback) | 6 | 1 | 6 | 84 |

The plan had 0.70 dropping 4 of the 6 non-faces; it drops 5, since the ball
(`_DSC1771`, 0.603) is under it too. The band keeps the non-faces because
they are face-sized: 0.69 to 1.06 of the judged face, the jersey of
`_DSC1627` (2.08) alone outside.

## Decision

The step's rule takes the option that drops more of the 6 non-faces while
losing fewer of the 6 real faces, the size band on a tie. Neither option
does both: the band loses none but drops 1, the 0.70 floor drops 5 but loses
1 (and any floor high enough to drop the hand loses 3). That is Trade-offs
2's case, the band keeping the jersey numbers because they are face-sized,
so the fallback is taken: on a frame with a trusted AF point the candidates
start at `sharpness::FACE_CONFIDENCE` (0.80) again, the behavior before
candidates-floor on that path (`allfaces::candidate_floor`); a frame
without one keeps 0.6, where every added face was real. A floor tuned
between `_DSC1653`'s 0.686 and `_DSC1514`'s 0.692 would sit on 13 faces of
one folder and still keep the hand and the undecidable face, so it was not
considered. The cost: the 6 real added faces are not judged again, 1 of
them on a frame at gate 5 or more (`_DSC1677`).

## Per-frame count changes (predicted, then confirmed)

Predicted from the first dump: each accepted candidate under 0.8 leaves
`judged`, `closed` when read closed (none was) and `soft` when its full-size
eye sharpness is under `fullsharp::LOW_BELOW` (0.110). No frame was near
`MAX_FACES`, so no candidate at 0.8 or more moves in.

| File | Before (judged / closed / soft) | Predicted | Confirmed |
| --- | --- | --- | --- |
| `_DSC1501.ARW` | 2 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| `_DSC1514.ARW` | 3 / 0 / 3 | 2 / 0 / 2 | 2 / 0 / 2 |
| `_DSC1544.ARW` | 1 / 0 / 1 | 0 / 0 / 0 | 0 / 0 / 0 |
| `_DSC1627.ARW` | 2 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| `_DSC1644.ARW` | 3 / 2 / 1 | 2 / 2 / 0 | 2 / 2 / 0 |
| `_DSC1653.ARW` | 1 / 0 / 1 | 0 / 0 / 0 | 0 / 0 / 0 |
| `_DSC1676.ARW` | 3 / 0 / 2 | 2 / 0 / 2 | 2 / 0 / 2 |
| `_DSC1677.ARW` | 5 / 0 / 2 | 4 / 0 / 2 | 4 / 0 / 2 |
| `_DSC1685.ARW` | 4 / 1 / 0 | 3 / 1 / 0 | 3 / 1 / 0 |
| `_DSC1751.ARW` | 4 / 0 / 0 | 3 / 0 / 0 | 3 / 0 / 0 |
| `_DSC1754.ARW` | 3 / 0 / 0 | 2 / 0 / 0 | 2 / 0 / 0 |
| `_DSC1771.ARW` | 3 / 0 / 0 | 2 / 0 / 0 | 2 / 0 / 0 |
| `_DSC1772.ARW` | 3 / 0 / 0 | 2 / 0 / 0 | 2 / 0 / 0 |

Every other frame is unchanged. Totals: 364 / 63 / 117 before, 351 / 63 /
113 predicted and confirmed, the candidates-floor measurement's "before".
The confirming run matched the prediction on all 300 rows (compared row by
row), and its dump lists no candidate under 0.8.

## Not tried: the mesh's presence

The dump also gives each accepted face's presence logit. The 6 non-faces
are at -6.7 to 6.7 and the undecidable face at -8.5, while 4 of the 6 real
faces are at 20.1 to 24.3 (the other two at -4.3 and -11.1). A presence
floor of about 10 on the AF path's 0.6 to 0.8 candidates would have kept
those 4 and dropped every non-face on this set. It is a third option the
plan did not name, fitted on 13 faces of one folder; it is left as a todo
candidate (`learnings.md`), not adopted here.

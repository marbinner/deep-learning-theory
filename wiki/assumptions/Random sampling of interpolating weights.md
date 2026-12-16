---
type: assumption
summary: The random-sampling baseline is the test accuracy at which the estimated density of interpolating weights is largest, the typical interpolating weight under the uniform prior conditioned on zero training error.
axis: algorithm
source: "[[pakman2026revisiting]]"
locator: "Section 1 and Table 2"
review: draft
---

The random-sampling baseline is the test accuracy at which the estimated density of interpolating weights is largest, the typical interpolating weight under the uniform prior conditioned on zero training error, following the Guess and Check sampling of Peleg and Hein (2024).

```quote
On the one hand, the work by Peleg & Hein (2024) used a Guess and Check (G&C) procedure: randomly sampling weight values until achieving zero training error.
[...]
Random sampling training corresponds to the maximum of the density curves in Figure 3.
```

## Remarks

- The passage from Section 1 describes the Guess and Check procedure of Peleg and Hein (2024); in this paper the random-sampling baseline is the maximum of the estimated density curves of interpolating states (Table 2 and Figure 3).

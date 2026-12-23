---
type: paper
title: "Large Deviations for Past-Dependent Recursions"
authors: [F. C. Klebaner, R. Liptser]
year: 1996
venue: "Problems of Information Transmission 32(4), 23–34"
arxiv:
doi:
url: "https://arxiv.org/abs/math/0603407"
summary: "A sequence that repeats a continuous map and adds small noise in every step follows a given path with a probability whose logarithm is minus the cost of the kicks that the path needs, and this gives the time of its exit from an interval."
review: draft
---

## What it shows

Each new value is a continuous function of the last few values and of a small random kick. The kicks are independent, and their size goes to zero.

- **Theorem 2.1**: the whole path satisfies a large deviation principle. The cost of a path is the sum over the steps of the cost of the smallest kick that makes the step. For Gaussian kicks and a map with added noise this is half the sum of the squared differences between each value and the image of the one before (Example 3.2).
- **Theorem 2.2 and Theorem 3.1**: for the linear map with a factor $a$ of absolute value below one, an upper bound on the exponent of the mean time of exit from $[-1,1]$, which is $\frac12(1-a^2)$, and the exact exponent of the probability of an exit within a given number of steps.

> [!notation]
> - $a$ — the factor of the linear map.

## Limits

- The time of exit is worked out for the linear map only.
- The noise is small while the map is fixed. Errors that depend on the past are not treated.

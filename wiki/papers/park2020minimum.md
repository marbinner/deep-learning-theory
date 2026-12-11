---
type: paper
title: "Minimum Width for Universal Approximation"
authors: ["Sejun Park", "Chulhee Yun", "Jaeho Lee", "Jinwoo Shin"]
year: 2021
venue: "International Conference on Learning Representations (ICLR) 2021"
url: "https://iclr.cc/virtual/2021/spotlight/3473"
arxiv: "2006.08859"
summary: "Characterizes the minimum width of ReLU networks for Lp approximation as max(d_x+1, d_y), shows that uniform approximation needs more, and gives tight widths for ReLU plus threshold networks."
review: draft
---

## What it shows

- **The Lp case is settled.** Theorem 1 states that for every finite exponent at least one, ReLU networks of width $m$ are dense in the Lp functions from the input space to the output space if and only if $m$ is at least the larger of the input dimension plus one and the output dimension (Section 3).
- **Uniform approximation is different.** Theorem 2 states that ReLU networks of width $m$ are dense in the continuous maps from the unit interval to the plane if and only if $m$ is at least three, while the larger of the input dimension plus one and the output dimension is two; so the Lp threshold does not carry over to the uniform norm in general (Section 3 and Section 5).
- **A threshold activation restores it.** Theorem 3 states that networks using both ReLU and the threshold activation are dense in the continuous functions on a compact set if and only if $m$ is at least the larger of the input dimension plus one and the output dimension (Section 3).
- **General activations.** Theorem 4 states that for any continuous non-polynomial activation that is continuously differentiable at one point with nonzero derivative there, networks of width at least the larger of the input dimension plus two and the output dimension plus one are dense in the Lp functions on a compact set, for every finite exponent (Section 3).
- **Table 1** collects the earlier upper and lower bounds of Lu et al. (2017), Hanin and Sellke (2017), Johnson (2019) and Kidger and Lyons (2020) beside these results (Section 1.1).

## Limits

- Theorem 2 is proved only for input dimension one and output dimension two; the paper says the same conclusion for general output dimensions is not established there.
- The width is the maximum over hidden layers, and depth is unbounded; the paper's results are existence results that choose the weights.
- Theorem 4 is an upper bound only.
- The paper appeared as a spotlight at ICLR 2021; the 2020 identifier is the first arXiv version, which the note reads.

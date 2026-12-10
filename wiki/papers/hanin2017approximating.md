---
type: paper
title: "Approximating Continuous Functions by ReLU Nets of Minimal Width"
authors: ["Boris Hanin", "Mark Sellke"]
year: 2017
arxiv: "1710.11278"
summary: "Shows that the minimal hidden width of a ReLU network that approximates every continuous function of d variables is exactly d+1, and gives depth estimates from the modulus of continuity."
review: draft
---

## What it shows

- **The minimal width for uniform approximation.** Theorem 1 states that for every input dimension at least one and every output dimension at least one, the minimal hidden width is at least the input dimension plus one and at most the input dimension plus the output dimension. For a scalar output the two bounds meet, so the minimal width is exactly $d+1$ (Section 1).
- **The upper bound is constructive.** Propositions 3 and 2 build a ReLU network of hidden width equal to the input dimension plus the output dimension that approximates a continuous function on a compact set, with depth of order the diameter of the set over the inverse modulus of continuity of the target, raised to $d+1$ (Sections 2 and 2.2).
- **The lower bound.** Section 3 constructs, for every input dimension, a continuous function on the unit cube with a compact level set that separates a bounded region from infinity, and shows that no ReLU network of hidden width equal to the input dimension approximates it uniformly (Section 3).
- **Residual connections change the answer.** The paper remarks that with skip connections a network of hidden width one is already universal if it may be arbitrarily deep (Section 1).

## Limits

- The networks have no skip connections; the remark above says that allowing them removes the width threshold.
- The result is for the ReLU activation. The paper says that extending it to other piecewise-linear activations such as the maximum of two affine functions does not seem straightforward (Section 1).
- The construction chooses the weights; no training algorithm is involved.
- The arXiv record lists no venue, so this note treats the paper as an arXiv preprint.

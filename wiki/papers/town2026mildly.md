---
type: paper
title: "Mildly Overparameterized ReLU Networks on Orthogonal Data: Incremental Learning and Implicit Bias"
authors: [James Town, Etienne Boursier, Ben Lewis, Matthias Englert, Ranko Lazić]
year: 2026
venue: "arXiv preprint"
arxiv: "2605.27097"
summary: Proves the whole saddle-to-saddle trajectory of a two-layer ReLU network on orthonormal inputs as the initialization vanishes, one unit per jump, and bounds the norm of the interpolator it ends at.
review: draft
---

## What it shows

- As the scale of the initialization goes to zero, gradient flow on a two-layer ReLU network with orthonormal training inputs, with time counted in units of the logarithm of the inverse scale, converges to a jump process between saddles of the loss. An algorithm computes the saddles and the jump times from the data and the initial directions of the units. The convergence covers the whole of training: [[Gradient flow on orthonormal data adds one ReLU unit at a time as the initialization vanishes]] (Theorem 2, Algorithm 1).
- The activation pattern that this needs has a large probability over the draw of the initial directions when the width is between about $\log(n)/\log(4/3)$ and far below $\exp(n \log(2)/2)$ (Proposition 2). An earlier work of one of the authors needed a unit that is active on all positive examples and one that is active on all negative ones, which takes a width of order $2^n$. The process then has two jumps only (Sections 4 and 5).
- The solution at the end does not have the smallest norm, and it is close: its squared norm is of order $\sqrt{n}$ for bounded labels, as the smallest one is: [[On orthonormal data the saddle-to-saddle path of a ReLU network ends within a constant factor of the least norm]] (Theorem 3).
- Figure 1 compares the process with training at small scales, with 6 units and 64 orthonormal inputs in dimension 64.

## Limits

- The inputs are exactly orthonormal, so $n \le d$ and every labelling can be fitted. The authors name weakly interacting data and clusters with orthogonal centres as the next cases (Section 6).
- Gradient flow, the squared loss, one hidden layer and one output. The flow is the one in which the derivative of the ReLU at zero is zero.
- The limit is in the scale of the initialization, at a fixed width and a fixed sample. No rate is given, so the paper does not say how small the scale has to be.
- The bound on the norm does not depend on the width, so it does not show how the norm falls as units are added. The authors leave this open (Section 5).
- There is no statement about the test error.

---
type: paper
title: "Uniform-in-Time Weak Propagation-of-Chaos in Shallow Neural Networks"
authors: [Margalit Glasgow, Joan Bruna]
year: 2026
venue: arXiv preprint
arxiv: "2605.22010"
summary: Bounds, at all training times, the distance between the function of a finite two-layer network and that of its mean-field limit, when the loss of the limit is known to decay fast enough.
review: draft
---

> [!notation]
> - $J$ — the integral over all training times of the square root of the excess loss of the infinitely wide network, which the paper writes `S`.

## What it shows

- Studies two-layer networks that average $m$ units and train only the input weights, by gradient flow or by gradient descent with a small step, on the whole data distribution or on a sample ([[Average of smooth units of a linear function with no output weights]]).
- Proves that the function of the network stays close to that of its [[Mean-field limit (definition)|mean-field limit]] at all training times at once, if the integral $J$ over all time of the square root of the excess loss of the limit is finite ([[A finite two-layer network stays close to its mean-field limit at all times when the loss of the limit decays fast enough]], Theorem 2 and Corollary 6). The condition holds if that loss decays faster than $t^{-2}$ ([[Mean-field loss whose square root is integrable over all time]]). Up to logarithms, the squared distance is of order $1/m$ if the decay is at least as fast as $t^{-6}$, and of a smaller power of $1/m$ for slower decays.
- Explains why only the functions can be compared for all times: the neurons may drift apart along directions that hardly change the output (Section 3).
- Measures $J$ in simulations of regression with ReLU units, which the theorem does not cover. Up to the time simulated, the integral converges for targets that are smooth enough, and for all the targets tried in $128$ input dimensions. It does not for the least smooth target in two input dimensions, and not for a target whose neurons have a singular distribution (Section 5).

## Limits

- The decay of the loss is an assumption on the limit and is not derived from the data or the target. It forces the target to be representable by the infinitely wide network.
- The bound grows exponentially with $J$, and so with the time the loss spends on a plateau. The paper names loss decays slower than $t^{-2}$, which it says are common in practice, and long plateaus as open cases (Section 6).
- Output weights are not trained. The paper believes that the theorem extends to them and has not verified all the details (Remark 5).
- The activation has three controlled derivatives. The ReLU is excluded.
- Training is noiseless; the case of stochastic gradient noise is not treated.

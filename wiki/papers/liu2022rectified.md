---
type: paper
title: "Flow Straight and Fast: Learning to Generate and Transfer Data with Rectified Flow"
authors: [Xingchao Liu, Chengyue Gong, Qiang Liu]
year: 2022
venue: "International Conference on Learning Representations (ICLR), 2023"
arxiv: "2209.03003"
summary: "Learns an ODE between two observed distributions by regressing the direction of the straight line joining a pair of samples, and repeats it on its own output."
review: draft
---

## What it shows

- The flow that follows the expected velocity of the linear interpolation of a coupling has the same marginal law as the interpolation itself, for every time, whatever the coupling (Theorem 3.3): the regression makes a non-causal path into a causal flow without changing the densities it carries.
- The coupling that the rectified flow induces from a coupling $(X_0, X_1)$ has no larger convex transport cost than the coupling it came from, for every convex cost at once (Theorem 3.5); the paper separately notes that the rectified coupling is deterministic, since it is constructed from an ODE model (Section 2.1).
- Under rectifiability, a coupling is straight exactly when it is a fixed point of the rectification map, when its rectified flow coincides with the linear interpolation, and when its interpolation paths do not cross, that is, when the integrated variance of the endpoint direction around its conditional mean vanishes (Theorem 3.6); a straight flow with constant speed is a one-step model, a single Euler step giving the exact endpoint (the definition of straightness in Section 2).
- Applying rectification recursively makes the flows straighter: the sum over the first $K$ steps of the straightness of the flow and of the crossing term of the coupling at the previous step is at most the mean squared endpoint distance, so the minimum over $k \le K$ of the two is of order $1/K$ (Theorem 3.7).
- A coupling that is optimal for a strictly convex cost is straight, and on the line the two notions coincide: a coupling on $\mathbb{R}$ is straight exactly when it is deterministic and monotone (Lemma 3.9), and then, when it exists, it is unique and simultaneously optimal for every convex cost for which a finite optimum exists (Theorems 3.8, 3.10). In dimension two and more a straight coupling need not be optimal for a given cost, since the costs do not share one optimal coupling.
- On images, one step of rectification already gives flows that yield good performance when simulated with a single Euler step, and the paper does not recommend applying too many reflow steps, as it may accumulate estimation error on the velocity field of the first coupling (the remark after Theorem 3.7).

## Limits

- The theorems are about the population regression problem and the exact velocity field. Nothing bounds the error of a neural network fitted to the objective from a finite sample, and nothing says how the straightness of the fitted flow compares with that of the exact one.
- The rate of Theorem 3.7 counts rectification steps, not samples: each step needs its own pairs, which the previous step generates, so the pairs of a later step are only as good as the model of the step before it.
- Theorems 3.6 and 3.8 need the coupling to be rectifiable, which is a condition on the expected velocity: it has to be locally bounded and the integral equation of the flow has to have a unique solution (Definition 3.2). Mena et al. 2025 show that the expected velocity of an interpolation need not be Lipschitz with a bound uniform in time even for smooth densities on a bounded support, which is what such a condition amounts to in practice.
- The experiments are on CIFAR-10 at $32 \times 32$ and on $256 \times 256$ datasets (LSUN Bedroom, LSUN Church, CelebA HQ to AFHQ Cat), with the network of DDPM++, and the claim that one step is enough rests on Fréchet inception distance and visual quality, not on a bound.
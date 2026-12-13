---
type: paper
title: "Memory-Efficient Adaptive Optimization"
authors: [Rohan Anil, Vineet Gupta, Tomer Koren, Yoram Singer]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
arxiv: "1901.11150"
summary: Introduces SM3, an adaptive optimizer that keeps one accumulator per set of a cover of the parameters rather than per parameter, cutting the memory of the second-order statistics to O(k), with regret bounds and experiments.
review: draft
---

> [!notation]
> - $r$ — an index over the sets of the cover, from $1$ to $k$.
> - $\mu_t(r)$ — the accumulated sum, up to step $t$, of the maximal squared gradient entry over the set $S_r$ of the cover.
> - $\nu_t(i)$ — the step-size accumulator of the parameter $i$: the minimum of the $\mu_t(r)$ over the sets that cover $i$.
> - $T$ — the number of steps of the run.
> - $D$ — an upper bound on the largest $\ell_\infty$ distance between the iterates and the comparator vector the regret is measured against.

## What it shows

- Introduces [[SM3]], an adaptive optimizer that maintains a cover of the parameters: $k$ non-empty sets whose union is the set of all parameter indices, one accumulator per set that sums the maximal squared gradient entry over the set, and a per-coordinate step size that is the minimum of the accumulators of the sets covering the coordinate (Section 3, Algorithm 1). The additional space is $O(k)$ rather than the space one accumulator per parameter needs, and when every parameter is its own set, SM3 reduces to Adagrad.
- Proves (Proposition 1) that for convex losses the $T$-round regret of SM3 is at most $2D$ times a sum over the parameters of the square root of the least, over the sets covering a parameter, of the accumulated maxima of the squared gradients over that set; when the cover is singletons this recovers Adagrad's bound exactly. For stochastic convex problems the bound translates to an $O(1/\sqrt{T})$ convergence guarantee for the average iterate (Section 3).
- Gives a variant SM3-II (Section 3.1, Algorithm 2) whose accumulator is tighter: Proposition 3 shows that its per-coordinate accumulator stays between the accumulated squared gradients of the coordinate and SM3's own, and the regret bound then scales with a smaller quantity; the experiments implement SM3-II, as it performed slightly yet consistently better (Sections 4 and 5).
- Chooses the cover in practice as the slices of co-dimension 1 of the parameter tensors, the rows and columns of a matrix, which matches the observed "activation patterns" in the gradients of embedding and intermediate layers and drops the memory of the adaptive statistics from $\Theta(mn)$ to $\Theta(m+n)$ for an $m \times n$ matrix (Section 4).
- Argues that SM3 and [[Adafactor]] differ in that Adafactor is only defined for matrix-shaped parameters while SM3 applies to tensors of arbitrary dimensions and to any predefined cover, that Adafactor is in essence a fixed learning-rate algorithm, being a memory-constrained variation of Adam, while SM3 adapts its learning rates in a data-driven manner similar to Adagrad, and that SM3 comes with convergence guarantees in stochastic convex optimization (Section 4).
- Reports experiments on WMT'14 machine translation with Transformer-Big, language modeling with BERT-Large, and image classification with AmoebaNet-D on ImageNet, where SM3 compares with Adam, Adagrad, Adafactor and SGD with momentum at a fraction of the memory of the adaptive baselines (Section 5).

## Limits

The convergence analysis (Proposition 1) is for online convex optimization, and the paper says that in this general setting the convergence of SM3 might be much worse, at least in theory, than its linear-memory counterpart Adagrad (Section 4). The argument that a cover compatible with the activation patterns makes the bound of SM3 of a similar order to Adagrad's is informal (Section 4).
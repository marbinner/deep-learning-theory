---
type: paper
title: "On the Power of Differentiable Learning versus PAC and SQ Learning"
authors: [Emmanuel Abbe, Pritish Kamath, Eran Malach, Colin Sandon, Nathan Srebro]
year: 2021
venue: "NeurIPS 2021"
arxiv: "2108.04190"
doi: 10.48550/arXiv.2108.04190
summary: Compares finite-precision mini-batch and full-batch gradient descent with PAC and statistical query learning, showing that power depends on gradient precision relative to batch or sample size.
review: draft
---

## What it shows

- Defines mini-batch stochastic gradient descent ($\mathsf{bSGD}$) and full-batch gradient descent ($\mathsf{fbGD}$) with gradients clipped to $[-1,1]^p$ and rounded to grid spacing $\rho$, a batch size $B$ or a fixed sample size $n$, $T$ iterations and $p$ parameters (Section 2, Equations (1)-(3)).
- For $\mathsf{bSGD}$, fine precision $\rho < 1/(8B)$ lets $T' = O(nd/\delta)$ steps simulate any $n$-sample PAC method with $d$-dimensional inputs (Theorem 1a), and for every batch size $B$, precision $\rho = \tau/16$ lets $O(k\log(k/\delta)/(B\tau^2))$ steps in total simulate an SQ method with $k$ queries and tolerance $\tau$ (Theorem 1d), equivalently $O(\log(k/\delta)/(B\tau^2))$ steps per query. Conversely, if $B\rho^2 > C\log(Tp/\delta)$, the $\mathsf{bSGD}$ method can be simulated by an SQ method with $Tp$ queries and tolerance $\rho/8$ (Theorem 1c), while PAC always simulates $\mathsf{bSGD}$ (Theorem 1b).
- For $\mathsf{fbGD}$ on a fixed sample of size $n$, fine precision $\rho < 1/(8n)$ lets $O(nd)$ steps simulate any $n$-sample PAC method (Theorem 3a); if $n\rho^2 > C(Tp\log(1/\rho)+\log(1/\delta))$, the run is simulable by an SQ method with $Tp$ queries and tolerance $\rho/8$ (Theorem 3c); and an SQ method with $k$ queries and tolerance $\tau$ is simulable by $\mathsf{fbGD}$ with $2k$ steps, $\rho = \tau/16$, and $n\rho^2 > C(k\log(1/\rho)+\log(1/\delta))$ (Theorem 3d).
- The analogous mini-batch results compare PAC and SQ with $\mathsf{bSGD}$ through the batch size $B$: fine precision $\rho < 1/(8B)$ simulates PAC (Theorem 1a) and coarse precision $B\rho^2 > C\log(Tp/\delta)$ is simulated by an SQ method of tolerance $\rho/8$ (Theorem 1c).
- With polynomially many bits of precision, $\mathsf{fbGD}$ equals PAC learning and its neural-network version equals polynomial-time PAC learning (Corollary 3); for $\mathsf{bSGD}$ there remains an intermediate range $1/\rho < B < \log(d)/\rho^2$ (Section 7).
- The source states that for $\mathsf{fbGD}$ the sample-size threshold for excluding SQ simulation depends polynomially on $T$ and $p$, and leaves open whether constant precision with polynomial $T$ and $p$ suffices to simulate every sample-based method (Section 6). It also says analogs for mini-batches drawn from a fixed training set should hold but are not proved there (Section 6).

> [!notation]
> - $\mathsf{bSGD}$ — finite-precision mini-batch stochastic gradient descent on a differentiable model.
> - $\mathsf{fbGD}$ — finite-precision full-batch gradient descent on a fixed sample.
> - $\rho$ — the grid spacing of the rounded gradient: the gradient precision.
> - $T$ — the number of gradient steps.
> - $\tau$ — the tolerance of a statistical query.
> - $\delta$ — the additive error allowed in the simulated method's risk.
> - $C$ — a constant independent of the other parameters.

## Limits

- The simulations construct a specially crafted differentiable model and initialization from the method being simulated; the source notes that this does not describe the power of ordinary neural-network training (Section 7).
- The theorem relating $\mathsf{fbGD}$ to SQ is not tight in $T$ and $p$: its sample-size threshold is $\tilde{\Omega}(Tp/\rho^2)$, unlike the logarithmic dependence for $\mathsf{bSGD}$ (Section 6).
- The fixed-training-set mini-batch hybrid is stated only as an expected analogue; the paper provides no theorem for it (Section 6).
- For $\mathsf{bSGD}$ with $\rho$ between the two thresholds (roughly $1/B < \rho < \sqrt{\log(d)/B}$), the paper leaves open where the model sits between SQ and PAC learning (Section 7).

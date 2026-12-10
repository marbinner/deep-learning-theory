---
type: result
title: "Optimal variable selection raises the perceptron storage capacity above the Cover-Gardner capacity"
summary: "For the perceptron with $\\rho$-sparse weights, the Cover-Gardner capacity $2\\rho$ is the load at which the feasible region of a typical variable-selection cluster vanishes, and optimal variable selection raises the capacity above it."
rigor: heuristic
provenance: published
source: "[[xu2025storage]]"
locator: "Sections 2, 5.1 and 5.2"
assumes: ["[[Uniform random patterns with independent uniform labels]]", "[[Sparse perceptron weights]]", "[[Proportional growth of the sample and the input dimension]]"]
independent-of: [initialization, objective, algorithm]
uses: ["[[Critical storage capacity]]", "[[Spherical perceptron]]"]
quantity: ["[[Critical storage capacity]]"]
models: ["[[Perceptron]]"]
about: ["[[Storage capacity of the perceptron]]"]
review: draft
---

Work under the [[Uniform random patterns with independent uniform labels|storage problem on uniform random patterns]] for a perceptron whose weight vector is [[Sparse perceptron weights|$\rho$-sparse]], with the sample and the input dimension growing in proportion ([[Proportional growth of the sample and the input dimension]]). The source's patterns are drawn independently and uniformly from $\{+1,-1\}^{d}$ or the $d$-dimensional sphere centered at the origin, and its labels are independent and uniform in $\{-1,+1\}$; the [[Spherical perceptron|spherical]] variant of the source is the sphere case, and its weights are the $\rho$-sparse ones. For each choice of the $\rho d$ coordinates that may be nonzero — a **cluster of selected variables** — the weight vectors that classify every pattern correctly and have norm$^2$ $\rho d$ concentrated on those coordinates form a feasible region, whose volume the calculation measures. The source's $\alpha_{\mathrm{CG}} = 2\rho$ is the load at which the feasible region of a typical cluster disappears; this wiki reads it as the [[Critical storage capacity]] of this setup, and a replica calculation that enumerates the clusters gives a capacity $\omega_{\mathrm{VS}} > \omega_{\mathrm{CG}}$ under optimal selection:

$$\omega_{\mathrm{CG}}(\rho) = 2\rho , \qquad \omega_{\mathrm{VS}} > \omega_{\mathrm{CG}} .$$

Below $\omega_{\mathrm{CG}}$ every choice of $\rho d$ coordinates admits a consistent perceptron; above it the feasible region survives in an exponential number of atypical clusters, and the replica-symmetric value $\omega_{\mathrm{VS}}$ is only an approximate solution, because the replica-symmetric solution violates the de Almeida–Thouless stability condition above $\omega_{\mathrm{CG}}$.

```quote
When the nonzero components of the weight vector are chosen at random, the Cover–Gardner theory immediately gives $P_{\rm c}/N=2\rho$. Our question, however, is fundamentally different: how large can $P_{\rm c}$ become when the optimal combination of nonzero components is selected?
```

> [!notation]
> - $\omega_{\mathrm{CG}}$ — the Cover–Gardner capacity: the load $\omega_{\mathrm{CG}} = 2\rho$ at which the feasible region of a typical variable-selection cluster vanishes.
> - $\omega_{\mathrm{VS}}$ — the capacity of the perceptron under optimal variable selection, the load at which no cluster of selected variables retains a feasible region; the source writes it `\alpha_{\mathrm{VS}}`.
> - $q_1$ — the typical similarity between weight vectors within one cluster of selected variables; the source writes it `q_{1}`.
> - $\alpha$ — the load of the source, the number of patterns per input dimension; the wiki writes the load as $\omega$.

## Derivation

In the source, Sections 3–5: write the number of variable-selection clusters whose feasible region is non-empty, as a limit of the volume to a small power; evaluate its average over the random patterns by the [[Replica method|replica method]], with the limit in the number of replicas taken first and the limit in the power of the volume taken after it; below $\omega_{\mathrm{CG}} = 2\rho$ the replica-symmetric entropy density of clusters equals the binary entropy of the selection ratio, and the overlap $q_1$ converges to $\rho$ as the load approaches $\omega_{\mathrm{CG}}$ from below, which defines $\omega_{\mathrm{CG}} = 2\rho$; above $\omega_{\mathrm{CG}}$ the rescaled variables remain finite and the entropy density of clusters decreases from the binary entropy to zero at $\omega_{\mathrm{VS}}$. The calculation is heuristic: the replica method is not rigorous, and the replica-symmetric solution violates the de Almeida–Thouless stability condition above $\omega_{\mathrm{CG}}$ (source, Sections 4 and 5.2).

## Remarks

- The Cover–Gardner value $2\rho$ is the answer for weights whose nonzero coordinates are chosen at random; the paper's question is what optimal selection adds, and its answer $\omega_{\mathrm{VS}} > \omega_{\mathrm{CG}}$ comes from a replica-symmetric calculation that is only approximate (source, Sections 2 and 5.2).
- The source's capacity is stated per input dimension; the source writes its number of patterns as `P` and its input dimension as `N`, and the ratio is $2\rho$. This note reads it as the load $\omega = n/d = 2\rho$ under [[Proportional growth of the sample and the input dimension]].
- The greedy-BIHT algorithm of the source's Section 6 separates random patterns beyond $2\rho$ in numerical experiments at $d = 64, 128, 256$; the experiments did not reach loads beyond $\alpha \gtrsim 1.5$, and the paper reports a discrepancy between the experimental results and the replica-symmetric prediction there (source, Sections 5.2 and 6).
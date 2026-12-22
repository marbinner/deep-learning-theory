---
type: conjecture
summary: Divided by log(sqrt(d)/s0), with s0 the initial norm of the attention vectors, the time at which attention heads first separate converges to a number that does not depend on the draw of the data or of the initialization.
status: open
provenance: published
source: "[[sagitova2026specialization]]"
locator: "Conjecture III.1, Appendix B"
assumes: ["[[Token extraction with hidden sequence-dependent directions]]", "[[Attention heads averaged with equal weight]]", "[[Independent Gaussian attention vectors with norm of order one]]", "[[Squared loss]]", "[[Fresh-batch SGD on attention heads with learning rate over batch size below one over the token dimension]]", "[[Token dimension tends to infinity at a fixed number of tokens and heads]]"]
uses: ["[[Overlaps of attention heads with hidden directions]]"]
quantity: "[[Specialization time of attention heads]]"
models: ["[[Teacher-student setup]]"]
architectures: ["[[Transformers]]"]
about: ["[[Specialization of attention heads]]", "[[Training dynamics of attention]]", "[[Abrupt transitions in training]]"]
review: draft
---

In the setting of [[SGD on averaged attention heads follows a closed gradient flow of their overlaps]], let $\tau_{\mathrm s}$ be the [[Specialization time of attention heads|specialization time]] for a small enough threshold $\delta>0$, and let $\sigma_0$ be the norm of the attention vectors at initialization. Then, as the token dimension $d\to\infty$, the rescaled time

$$\frac{\tau_{\mathrm s}}{\log\left(\sqrt d/\sigma_0\right)}$$

converges to a deterministic value. The value does not depend on the draw of the hidden directions, of the sequences or of the initialization, nor on $d$, $\sigma_0$ or $\delta$.

```quote
Under the rescaling $\tilde{\tau}^{\mathrm{s}}=\tau^{\mathrm{s}}\log(\sqrt{D}/\eta)^{-1}$, in the limit $D\to\infty$, $\tilde{\tau}^{\mathrm{s}}$ converges to a deterministic value, independent of the realization of the data $k^{*},X,y$, of the initialization $k^{(0)}$ and of $D,\eta,\delta$.
```

```figure
id: head-specialization-time
title: Time until attention heads separate, by token dimension
about: The curves show the leading term of the heuristic argument of the source: the specialization time is the logarithm of the square root of the token dimension over the initial norm of the attention vectors, divided by the rate at which identical heads separate. Time is measured in units of one over that rate, so no value of the rate is assumed. A term that stays bounded as the dimension grows is left out. It is a formula, not a simulation.
x: token dimension *d* | 10 .. 1000000 | log
y: specialization time, in units of 1/*c* | 0 .. 12
control: s | initial norm of the attention vectors | 0.01 .. 1 step 0.01 | 0.1
series: initial norm set by the control | ln(sqrt(x)/s)
series: initial norm 1 | ln(sqrt(x)) | grey
```

> [!notation]
> - $\tau_{\mathrm s}$ — the specialization time, in units of the learning rate times the number of steps.
> - $\delta$ — the threshold on the distance between the overlaps of two heads.
> - $\sigma_0$ — the norm of an attention vector at the start.
> - $c$ — the rate at which the heads leave the state in which they are identical.

## Remarks

- **The heuristic argument** (Appendix B). Near the state of identical heads the distance between the heads grows like $\mathrm{e}^{c\tau}$, where $c$ is minus the most negative eigenvalue of the Hessian there. It starts at order $\sigma_0/\sqrt d$. So the time to reach any fixed distance is $\frac1c\log(\sqrt d/\sigma_0)$ plus a term that stays bounded, and the rescaled time tends to $1/c$.
- **The numerics.** SGD with $T=5$ tokens, two heads, two directions, one of which flips its sign, and 100 runs for each point: the mean of the rescaled time collapses to one value for several $d$ as $\sigma_0\to0$, and its variance goes to zero only when $d\to\infty$ (Figure 6). A task that detects handwritten digits at fixed $d=784$ gives a value for each digit (Figure 7).
- The conjecture says that the transition is sharp on the scale of $\log d$. The spread of $\tau_{\mathrm s}$ itself stays of order one in the argument above.

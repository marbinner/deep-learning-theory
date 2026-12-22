---
type: result
summary: In a solvable case with one token, no differential equation of fixed finite dimension, started continuously from the initial spectrum, gives the trace of a trained tied attention matrix for all initial spectra.
rigor: proved
kind: proposition
provenance: published
source: "[[xu2026highdimensional]]"
locator: "Appendix D.3"
assumes: ["[[Attention-indexed model]]", "[[Tied attention matrix]]", "[[Squared loss]]", "[[Token dimension tends to infinity at a fixed number of tokens and heads]]", "[[Gradient flow (definition)]]", "[[Attention factors with bounded operator norm and converging spectral moments]]"]
uses: ["[[SGD on a tied attention matrix follows an infinite hierarchy of spectral moments]]"]
quantity: "[[Joint spectral moments of attention matrices]]"
models: ["[[Teacher-student setup]]"]
architectures: ["[[Transformers]]"]
about: ["[[Training dynamics of attention]]"]
review: draft
---

Consider one token, one trained tied matrix $A_1$ and one fixed matrix $A_2=cI_d$ with $c>0$, with the [[Squared loss]] $(\bar g_1-\bar g_2)^2$ between their centred scores and no weight decay. In the limit of [[SGD on a tied attention matrix follows an infinite hierarchy of spectral moments]], each eigenvalue $\zeta$ of $A_1$ follows $\dot\zeta=4c\zeta-4\zeta^2$ on its own, so that

$$\frac1d\operatorname{tr}A_1(\tau)\;\to\;\int\frac{c\,\zeta}{\zeta+(c-\zeta)\,\mathrm{e}^{-4c\tau}}\,\mathrm{d}\nu_0(\zeta),$$

where $\nu_0$ is the limiting distribution of the eigenvalues of $A_1$ at initialization. There is no differential equation in a fixed number of variables, with initial values that depend continuously on $\nu_0$, whose solutions give this function of $\tau$ for every $\nu_0$.

```quote
Since $M$ is arbitrary, no fixed finite-dimensional ODE with a continuous initialization map can reproduce this family of trajectories. This shows that the infinite-dimensionality of (11) is intrinsic and cannot in general be removed by replacing the moment hierarchy with a fixed finite set of order parameters.
```

> [!notation]
> - $A_1$ — the trained attention matrix.
> - $A_2$ — the fixed attention matrix of the teacher.
> - $c$ — the size of the teacher.
> - $\bar g_1$ — the centred score of the student on the token, and $\bar g_2$ that of the teacher.
> - $\zeta$ — an eigenvalue of the student.
> - $\nu_0$ — the limiting distribution of the eigenvalues of the student at initialization.
> - $\tau$ — rescaled training time.

## Proof

Appendix D.3. Take $\nu_0$ with finitely many atoms at fixed distinct positive points other than $c$. The functions of $\tau$ that the atoms contribute are linearly independent, so the curve determines the weights of the atoms. If a system with a fixed number of equations gave every curve, the map from the weights to its initial state would be continuous and injective. With enough atoms the weights fill an open set of larger dimension than the system has, and then no such map exists, by the invariance of domain.

## Remarks

- **What is excluded.** One finite system for all initial spectra, with a continuous map from the spectrum to its initial state. The statement leaves room for a finite description of a smaller family of initial spectra, one with a fixed number of parameters, and for an approximate description: [[Truncating the moment hierarchy of tied attention has an exponentially small error]].
- The example has one token, so there is no softmax over positions and no attention pattern. It is a quadratic network. The source uses it to show that the infinite hierarchy is not an effect of the choice of coordinates.
- The example has no weight decay, so it is about the limiting equations. Theorem 2, which derives them from SGD, asks for a weight decay above a threshold. The source says that a bound on the operator norms known in advance would do as well (remark after Assumption 2).
- If the attention matrix is trained directly instead of through a factor, SGD does close on finitely many variables: the traces and the two kinds of second moments, on every fixed interval of rescaled time (Theorem 4, used in [[An attention matrix trained directly can stay uninformed about its teacher for order d squared log d samples|the proof on directly trained matrices]]). The infinite hierarchy comes from the factorization.

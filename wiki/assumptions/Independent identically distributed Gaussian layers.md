---
type: assumption
summary: Every layer of a deep linear network is drawn independently from the same Gaussian distribution, with the width sent to infinity.
axis: initialization
source: "[[huh2023low]]"
locator: "Theorem 3.1"
review: draft
---

The layers $W^{(1)}, \dots, W^{(L)}$ of a [[Deep linear network (definition)|deep linear network]] are drawn independently from the same Gaussian distribution, all with the same variance, and the width of the network goes to infinity.

```quote
where the components of the matrices $W_{1}$ to $W_{L}$ are drawn i.i.d from a Gaussian. Characterizing such density function is, in general intractable, or otherwise very difficult. However, in the asymptotic case where $dim(W)\rightarrow\infty$ and $W$ is square, the density function admits the following concise closed-form
```

## Remarks

- The condition is the initialization assumption of [[huh2023low]]'s Theorem 3.1, which is asymptotic in the width: the source says the empirical spectral distribution of finite-width models is well approximated by random matrix theory in practice (Appendix B).
- The source draws the layers from a distribution it writes `\mathcal{W}` and does not fix its variance; the theorem is stated for "the same Normal distribution" for every layer.
- For a fully connected network with the $1/m_{l-1}$ scaling of [[Gaussian initialization of a fully connected network]], this is i.i.d. Gaussian layers only when the variances are chosen to match; the theorem's statement is about equal-variance i.i.d. draws.

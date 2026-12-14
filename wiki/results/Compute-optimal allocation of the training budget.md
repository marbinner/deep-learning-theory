---
type: result
summary: With a fixed compute budget and no other constraint, the fitted learning curves give an optimal allocation in which model size grows as the 0.73 power of compute, the number of steps hardly grows, and training stops well before convergence.
rigor: empirical
provenance: published
source: "[[kaplan2020scaling]]"
locator: "Section 6 and Table 6"
uses: ["[[Power-law scaling of the loss with parameters, data and compute]]", "[[Joint dependence of the loss on model size and dataset size]]"]
about: ["[[Neural scaling laws]]"]
review: draft
---

With a fixed training compute budget $C$ and no constraint on the model size or the available data, the allocation that minimises the loss fitted in [[Power-law scaling of the loss with parameters, data and compute]] and [[Joint dependence of the loss on model size and dataset size]] is

$$p \propto C^{0.73}, \qquad B \propto C^{0.24}, \qquad t \propto C^{0.03}, \qquad n = B t \propto C^{0.27},$$

where $p$ is the number of non-embedding parameters, $B$ the batch size, $t$ the number of parameter updates and $n$ the number of training tokens. The allocation holds at the batch size the paper writes for it: far below the critical batch size $B_{\mathrm{crit}}$, where the compute the run spends is least (Eq. (5.5)); the number of steps is then the lower bound $S_{\min}$, the fewest steps that reach the loss (Eq. (5.4), which the paper writes for training at $B \gg B_{\mathrm{crit}}$); and $n = Bt$ grows as $C^{0.27}$, the rate Table 6 tags "(1 epoch)". The paper computes that one-epoch rate at the critical batch size, where the compute is twice the adjusted compute and no data is re-used (Eq. (6.7)), and calls it the fastest rate at which the dataset can grow productively, since training is then for a single epoch; the allocation itself runs far below that batch size. The loss at the optimum follows $R(C) \asymp C^{-0.050}$. The allocation spends most of a growing budget on larger models and on the batch size, which grows with the critical batch size as $B \propto B_{\mathrm{crit}}$, increases the data only slowly, and stops training well before convergence: the fitted optimum is about ten per cent above the converged loss.

```quote
When working within a fixed compute budget $C$ but without any other restrictions on the model size $N$ or available data $D$, we attain optimal performance by training very large models and stopping significantly short of convergence [...] with data requirements growing very slowly as $D\sim C^{0.27}$ with training compute. [...] Given $L(C_{\rm min})$, it is natural to ask for the optimal model size $N(C_{\rm min})$ that provides the minimal loss with a given quantity of training compute. [...] We observe that $N(C_{\rm min})$ can be fit very well with a power-law

$$N(C_{\rm min})\propto(C_{\rm min})^{0.73}.$$ (6.1)

[...] This leads us to conclude that the optimal number of steps will only grow very slowly with compute, as

$$S_{\rm min}\propto(C_{\rm min})^{0.03},$$ (6.2)

matching the empirical results in Figure 14. In fact the measured exponent is sufficiently small that our results may even be consistent with an exponent of zero. [...] Thus we conclude that as we scale up language modeling with an optimal allocation of computation, we should predominantly increase the model size $N$, while simultaneously scaling up the batch size [...] with negligible increase in the number of serial steps. [...] The optimal parameters for compute efficient training are given by:

| Compute-Efficient Value | Power Law | Scale |
|---|---|---|
| $N_{{\rm opt}}=N_{e}\cdot C_{{\rm min}}^{p_{N}}$ | $p_{N}=0.73$ | $N_{e}=1.3\cdot 10^{9}$ params |
| $B\ll B_{{\rm crit}}=\frac{B_{\ast}}{L^{1/\alpha_{B}}}=B_{e}C_{{\rm min}}^{p_{B}}$ | $p_{B}=0.24$ | $B_{e}=2.0\cdot 10^{6}$ tokens |
| $S_{{\rm min}}=S_{e}\cdot C_{{\rm min}}^{p_{S}}$ (lower bound) | $p_{S}=0.03$ | $S_{e}=5.4\cdot 10^{3}$ steps |
| $D_{{\rm opt}}=D_{e}\cdot C_{{\rm min}}^{p_{D}}$ (1 epoch) | $p_{D}=0.27$ | $D_{e}=2\cdot 10^{10}$ tokens |
```

## Method

The exponents are obtained by substituting $t = C/(6 p B)$ into the fitted learning curve $R(p,t)$ and minimising over $p$ at fixed $C$, which gives $R(C)$ and the allocation as power laws; the paper then checks them against the empirical optimum at each budget. The empirical fits are $p \propto C^{0.73}$, $B \propto C^{0.24}$ and $t \propto C^{0.03}$, and the prediction from the learning-curve fit is $p \propto C^{0.71}$. The paper notes that a model between $0.6$ and $2.2$ times the optimal size costs at most about twenty per cent more compute.

## Remarks

- The paper states that the measured exponent for the number of steps is small enough that the results "may even be consistent with an exponent of zero".
- The batch size in the allocation is scaled as the critical batch size of their Section 5.1, at which the time and compute costs of data parallelism are balanced.
- Appendix B.3 compares compute-efficient training with the typical practice of training until a model is close to convergence: compute-efficient training uses about $7.7$ times fewer parameter updates, $2.7$ times more parameters and $65$ per cent less compute to reach the same loss.
- [[hoffmann2022training]] estimate different exponents for the same question from a larger set of models and a matched learning-rate schedule; see [[Compute-optimal allocation scales parameters and data equally]].

---
type: result
summary: In Chavdarova et al.'s finite-sum bilinear experiment with n=d=100, the uniformly averaged stochastic alternating update AltSGD fails to converge, while averaged variance-reduced extragradient converges.
rigor: empirical
provenance: published
source: "[[chavdarova2019reducing]]"
locator: "Section 3.3 and Figure 5"
assumes: ["[[Stochastic bilinear game]]", "[[Stochastic alternating gradient descent-ascent]]", "[[Chavdarova's alternating-update experiment has 100 coordinates]]"]
unreported: [data, target, architecture, initialization]
about: ["[[Noise in alternating gradient updates]]", "[[Min-max optimization]]"]
review: draft
---

On the finite-sum [[Stochastic bilinear game]] of Section 3.3 of [[chavdarova2019reducing]], with 100 terms and 100 coordinates, [[Chavdarova's alternating-update experiment has 100 coordinates|as the source sets them]] and uniform sampling averaged over five seeds, the uniformly averaged [[Stochastic alternating gradient descent-ascent|stochastic alternating update]] AVG-AltSGD fails to converge to the Nash equilibrium. The uniformly averaged variance-reduced extragradient AVG-SVRE converges sublinearly on the same problem.

```quote
We compare variants of the following algorithms (with uniform sampling and average our results over 5 different seeds):

(i) AltSGD: the standard method to train GANs–stochastic gradient with alternating updates of each player.
(ii) SVRE: Alg. 1.

The AVG prefix correspond to the uniform average of the iterates, $\bar{\bm{\omega}}:=\frac{1}{t}\sum_{s=0}^{t-1}{\bm{\omega}}_{s}$. We observe in Fig. 5 that AVG-SVRE converges sublinearly (whereas AVG-AltSGD fails to converge).
```

## Method

The source solves the unconstrained finite-sum game of Eq. (11), with diagonal matrices $A_i$ and random intercept vectors of scale $1/\sqrt{100}$, using uniform sampling and averaging over five random seeds. It compares the uniformly averaged AltSGD with averaged SVRE and reports their squared distance to the equilibrium in Figure 5.

## Remarks

- The source describes AltSGD as the standard stochastic alternating method; it does not specify whether the two players' gradient samples are reused or independent, so this observation does not isolate the effect of sharing a minibatch between the players.
- The same paper proves a divergence theorem for independent-sample stochastic extragradient on a closely related game ([[Independent-sample stochastic extragradient diverges on a finite-sum bilinear game]]), but it does not prove a divergence theorem for AltSGD.

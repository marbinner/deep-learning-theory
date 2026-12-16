---
type: assumption
summary: The alternating-update experiment of Chavdarova et al. uses dimension and number of terms both equal to 100, with five seeds and uniform sampling.
axis: regime
source: "[[chavdarova2019reducing]]"
locator: "Section 3.3, setup of Figure 5"
review: draft
---

In the experiment of Section 3.3 of [[chavdarova2019reducing]], the dimension and number of finite-sum terms are both 100. The comparison averages the results over five seeds, uses uniform sampling, and runs the standard stochastic alternating update AltSGD and stochastic variance-reduced extragradient SVRE.

```quote
The example (24) for $\epsilon=0$ seems to be challenging in the stochastic setting since all the standard methods and even the stochastic extragradient method fails to find its Nash equilibrium (note that this example is not strongly monotone). We set $n=d=100$, and draw $[{\bm{A}}_{i}]_{kl}=\delta_{kli}\text{ and }[{\bm{b}}_{i}]_{k},[{\bm{c}}_{i}]_{k}\sim\mathcal{N}(0,1/d)\,,\;1\leq k,l\leq d$, where $\delta_{kli}=1$ if $k=l=i$ and $0$ otherwise.
```

> [!notation]



## Remarks

- The condition records the size and sampling of the empirical comparison; the objective itself is the [[Stochastic bilinear game]] of Eq. (11) in the source.
- The source reports no asymptotic limit for this experiment: it is a finite run of 100 terms and 100 coordinates averaged over five seeds.

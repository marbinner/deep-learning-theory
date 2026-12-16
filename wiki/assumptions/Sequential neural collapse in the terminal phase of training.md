---
type: assumption
summary: In the terminal phase of sequential training, within-class feature variation vanishes, class means approach a simplex ETF, and classifier weights align with the feature means.
axis: trajectory
source: "[[lanzillotta2026heads]]"
locator: "Section 3.1, Section 3.2, Appendix C.3 (Definitions 4–6)"
review: draft
---

The analysis is in the terminal phase of training, after the training loss has reached zero and features stabilize. The feature map $g_t$ at time $t$ satisfies the three neural-collapse conditions: within-class variation vanishes, the centered means of the classes form a simplex equiangular tight frame with squared norm $\beta_t$, and the classifier weight matrix aligns with the centered class means up to scale.

```quote
Recent work (Papyan et al., 2020; Lu and Steinerberger, 2022) characterizes the geometry of representations in the terminal phase of training (TPT) the regime in which the training loss has reached zero and features stabilize. In this regime, features converge to a highly symmetric configuration known as Neural Collapse (NC), which is provably optimal for standard supervised objectives and emerges naturally under a range of optimization dynamics (Tirer and Bruna, 2022; Súkeník et al., 2025).

We denote the feature class means by $\mu_{c}(t)=\mathbb{E}_{x\in X_{c}}[\phi_{t}(x)]$, $\tilde{\mu}_{c}(t)$ the centered means, and the matrix of centered means by $\tilde{U}(t)$. We focus on first three properties defining NC: [...] Within-class variability vanishes as features collapse to their class means: $\phi_{t}(x)\to\mu_{c}(t)$ [...] Centered class means form a simplex Equiangular Tight Frame (ETF). [...] Classifier weights align with the class means up to scaling, i.e., $W_{h}^{\top}(t)\propto\tilde{U}(t)$.
```

> [!notation]
> - $g_t$ — the feature map at time $t$; the source writes it `\phi_t`.
> - $a$ — a class index; the source writes it `c`.
> - $\mu_a(t)$ — the mean feature of class $a$ at time $t$; the source writes `\mu_c`.
> - $\tilde\mu_a(t)$ — the centered mean feature of class $a$.
> - $\tilde{U}(t)$ — the matrix whose columns are the centered class means.
> - $\beta_t$ — the squared norm of the centered class means in the simplex ETF.
> - $V_t$ — the classifier weight matrix at time $t$; the source writes it `W_h(t)`.

## Remarks

- The source models the limit of long training times and states that neural collapse emerged quickly in its image experiments; it does not prove that gradient descent on a continual-learning objective reaches this state (Section 3.2).
- In the sequential setting the collapse is on the current training data (current task plus replay buffer); population and observed statistics are distinguished in the source (Section 3.2).

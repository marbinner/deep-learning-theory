---
type: assumption
summary: The mean radius, number of pretraining tasks and input dimension satisfy the source's three high-dimensional bounds.
axis: regime
source: "[[frei2024trained]]"
locator: "Assumptions (A1)–(A3), Section 3.2"
review: draft
---

Let $\delta\in(0,1)$ and let $T$ be the number of pretraining tasks, $k$ the number of labelled examples per task, $r$ the radius of the pretraining class-mean sphere and $\Lambda$ the covariance of the input noise. There are constants $C>1$ and $c_T>0$ such that

$$r^2 \ge C^2\sqrt{d\operatorname{tr}(\Lambda^2)} \vee C^2\left(\frac{\operatorname{tr}(\Lambda)}{d}\vee\sqrt{\frac{\operatorname{tr}(\Lambda^2)}{k}}\vee\lVert\Lambda\rVert_2\right)\log(2T/\delta),$$

$$T \ge c_T d, \qquad d \ge C\log^4(2T^2/\delta).$$

```quote
We fix a probability threshold $\delta\in(0,1)$, and we shall show that all of our results hold with probability at least $1-\delta$ provided the absolute constant $C>1$ appearing below is a large enough universal constant (independent of $d$, $B$, $\Lambda$, and $\delta)$.

- (A1)

$R$ is large enough so that

$\displaystyle R^{2}\geq C^{2}\sqrt{d\tr(\Lambda^{2})}\vee C^{2}\left(\frac{\tr(\Lambda)}{d}\vee\sqrt{\frac{\tr(\Lambda^{2})}{N}}\vee\|\Lambda\|_{2}\right)\log(2B/\delta)$

- (A2)

For some $c_{B}>0$, we have $B\geq c_{B}d$, and

- (A3)

$d\geq C\log^{4}(2B^{2}/\delta)$.
```

> [!notation]
> - $\delta$ — the probability threshold in the source's bounds.
> - $T$ — the number of pretraining tasks; the source writes it `B`, which this wiki reserves for the batch size.
> - $r$ — the radius of the pretraining class-mean sphere; the source writes it `R`.
> - $\Lambda$ — the covariance matrix of the input noise.
> - $C$ — an absolute constant larger than one.
> - $c_T$ — the constant in the lower bound on the number of pretraining tasks; the source writes it `c_B` and allows it to be non-constant, so it may depend on $d$.

---
type: definition
kind: quantity
summary: The worst-case risk of the best estimator over a class of problems, the quantity that a minimax lower bound lower-bounds.
aliases: [Minimax estimation risk]
source: "[[schmidt2020nonparametric]]"
locator: "Section 3, Theorem 3"
review: draft
---

The **minimax risk** over a class of problems is the worst-case risk of the best estimator over the class: for a risk $R(\hat f, P)$ of an estimator $\hat f$ at a problem $P$, where a problem is a target together with the design and noise model that generate the data from it,

$$
\inf_{\hat f}\sup_{P\in\mathcal P}R(\hat f,P),
$$

where the infimum runs over every estimator computed from the data and the supremum runs over the class $\mathcal{P}$. A **minimax lower bound** is a lower bound for this quantity: it says that every estimator, whatever its architecture or algorithm, has risk at least as large on some problem of the class. In the two regression examples of [[Minimax lower bounds]] the problem $P$ is the target function together with the design and noise model, and the two sources write the same quantity as $\inf_{\widehat{f}_{n}}\sup_{f_{0}}R(\widehat{f}_{n},f_{0})$ and $\inf_{\hat f}\sup_{\Pi}\overline{R}_{\Pi}(\hat f)$.

```quote
There exists a positive constant $c,$ such that [...] where the $\inf$ is taken over all estimators $\widehat{f}_{n}.$
```

> [!notation]
> - $P$ — a problem: a target together with the design and noise model that generate the data from it.
> - $\mathcal{P}$ — the class of data-generating problems over which the worst case is taken.
> - $\mathcal{G}(q,\mathbf{d},\mathbf{t},\bm{\beta},K)$ — the class of composition targets that the quoted theorem takes the supremum over: [[Target in a Holder ball of a composition class|the composition class]]; its arguments are the source's letters for the depth $q$, the dimension vector $\mathbf{d}$, the active-variable vector $\mathbf{t}$, the smoothness vector $\bm{\beta}$ and the radius $K$ of that class, which this wiki writes $\rho$.
> - $q$ — the depth of the composition in the source's class notation.
> - $\mathbf{d}$ — the dimension vector of the composition in the source's class notation.
> - $\mathbf{t}$ — the vector of active-variable counts of the composition in the source's class notation.
> - $\bm{\beta}$ — the vector of Hölder smoothness indices of the composition in the source's class notation.
> - $\Pi$ — the task distribution: the distribution each task's regression function is drawn from; the supremum in the in-context lower bound runs over task distributions supported on the Besov ball.
> - $N$ — the number of in-context observations of one task: the context length, as in [[anato2026softmax]].
> - $T$ — the number of training tasks the transformer of [[anato2026softmax]] is pretrained on.

## Remarks

- The definition fixes only the order of the two quantifiers: the best estimator is taken first, and the worst case of the class second. An estimator that attains the infimum is called minimax optimal when its worst-case risk has the same power of the sample size as the lower bound; an estimator that attains it up to constants is rate-optimal up to constants. The two statements embedded in [[Minimax lower bounds]] each pair such a lower bound with a matching upper bound: [[The compositional minimax rate is a lower bound for every estimator]] with a near-empirical-risk-minimum deep ReLU estimator, and [[No in-context rule beats the minimax rate over Besov balls]] with an empirical risk minimizer over a constructed transformer class.
- The two sources write the same quantity with different sample sizes: $n$ regression observations in [[schmidt2020nonparametric]], and the context length $N$ of one task, uniformly over every pretraining budget $T$, in [[anato2026softmax]]. The second lower bound holds for every task distribution supported on the Besov ball and for every $T$; its hard distribution may depend on $N$, and the source says the bound establishes optimality in the context size but does not establish optimality of the sufficient pretraining budget (end of the proof of Proposition G.2).
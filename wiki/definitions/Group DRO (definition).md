---
type: definition
kind: procedure
aliases: [Group distributionally robust optimization, Group DRO]
summary: DRO over all mixture distributions of a known set of groups, whose worst-case risk equals the maximum expected loss over the groups.
source: "[[sagawa2020distributionally]]"
locator: "Section 2, Equations (3) and (4)"
axis: objective
review: draft
---

Let a distribution $P$ be a mixture of $G$ groups $P_1,\dots,P_G$ with indices $\mathcal{G}=\{1,\dots,G\}$, and let $\Delta_G$ be the probability simplex of dimension $G-1$. **Group DRO** (group distributionally robust optimization) uses as ambiguity set the set of all mixtures of the groups,
$$\mathcal{Q}=\left\{\sum_{g=1}^{G}q_g P_g : q\in\Delta_G\right\}.$$
Because the maximum of a linear function over the simplex is attained at a vertex, the worst-case risk equals the maximum expected loss over the groups:
$$\mathcal{R}(\theta)=\sup_{Q\in\mathcal{Q}}\mathbb{E}_{(x,y)\sim Q}[\ell(\theta;(x,y))]=\max_{g\in\mathcal{G}}\mathbb{E}_{(x,y)\sim P_g}[\ell(\theta;(x,y))].$$
Given a training sample of triples $(x_i,y_i,g_i)$ and the empirical group-$g$ distribution $\hat P_g$ over the training examples with group $g$, the group DRO estimator is
$$\hat\theta_{\mathrm{DRO}}\in\arg\min_{\theta\in\mathcal{M}}\hat{\mathcal{R}}(\theta),\qquad \hat{\mathcal{R}}(\theta)=\max_{g\in\mathcal{G}}\mathbb{E}_{(x,y)\sim\hat P_g}[\ell(\theta;(x,y))].$$
The group of a training example is known during training, and the group label is not available at test time. The gap $\mathcal{R}(\theta)-\hat{\mathcal{R}}(\theta)$ is the worst-group generalization gap.

```quote
We define the uncertainty set $\mathcal{Q}$ as any mixture of these groups,
i.e., $\mathcal{Q}:=\{\sum_{g=1}^{m}q_{g}P_{g}:q\in\Delta_{m}\}$,
where $\Delta_{m}$ is the $(m-1)$-dimensional probability simplex;
this choice of $\mathcal{Q}$ allows us to learn models that are robust to group shifts.
Because the optimum of a linear program is attained at a vertex,
the worst-case risk (2) is equivalent to a maximum over the expected loss of each group,

$\displaystyle\mathcal{R}(\theta)$
$\displaystyle=\underset{g\in\mathcal{G}}{\max}\ \mathbb{E}_{(x,y)\sim P_{g}}[\ell(\theta;(x,y))].$

(3)

We assume that we know which group each training point comes from—i.e., the training data comprises $(x,y,g)$ triplets—though we do not assume we observe $g$ at test time, so the model cannot use $g$ directly.
Instead, we learn a group DRO model minimizing the empirical worst-group risk $\hat{}\mathcal{R}(\theta)$:

$\displaystyle{\hat{\theta}_{\text{DRO}}}:=\underset{\theta\in\Theta}{\vphantom{\sup}\argmin}\Bigl\{\hat{}\mathcal{R}(\theta):=\underset{g\in\mathcal{G}}{\vphantom{\argmin}\max}\ \mathbb{E}_{(x,y)\sim{\hat{P}}_{g}}[\ell(\theta;(x,y))]\Bigr\},$

(4)

where each group ${\hat{P}}_{g}$ is an empirical distribution over all training points $(x,y,g^{\prime})$ with $g^{\prime}=g$
(or equivalently, a subset of training examples drawn from $P_{g}$).
```

> [!notation]
> - $Q$ — a probability distribution on the data space.
> - $G$ — the number of groups in the mixture.
> - $\mathcal{G}$ — the set of group indices $\{1,\dots,G\}$.
> - $g$ — an index of a group.
> - $P_g$ — the probability distribution of group $g$.
> - $\hat P_g$ — the empirical distribution of group $g$ in the training sample.
> - $\Delta_G$ — the probability simplex of dimension $G-1$.
> - $q_g$ — the mixture weight of group $g$ in $q\in\Delta_G$.
> - $\mathcal{Q}$ — the ambiguity set: the family of distributions under which the worst-case risk is taken.
> - $\mathcal{R}(\theta)$ — the worst-group risk of the model with parameters $\theta$.
> - $\hat{\mathcal{R}}(\theta)$ — the empirical worst-group risk on the training sample.
> - $\hat\theta_{\mathrm{DRO}}$ — the group DRO estimator.
> - $\mathcal{M}$ — the set of allowed models (parameter vectors $\theta$).

## Remarks

- The source writes the number of groups as `m` and the parameter set as `\Theta`; this note writes $G$ and $\mathcal{M}$, because $m$ is the width and $\Theta$ is the neural tangent kernel throughout the wiki.
- The definition requires the group label $g$ for every training example but not for a test example. The groups are chosen from prior knowledge of a spurious attribute and the label (Section 2.1 of [[sagawa2020distributionally]]).
- The ambiguity set is a set of mixtures of the fixed group distributions; it is not a divergence or kernel ball around the training distribution. The source's empirical and theoretical results in Section 3 and Section 4 are about this objective.

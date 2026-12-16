---
type: definition
kind: property
summary: A one-sided exponential moment condition on the excess loss requiring the expected exponential of the loss gap to be at most one.
axis: [data, target, architecture, objective]
source: "[[vanerven2015fast]]"
locator: "Definition 3.4, Eq. (12), and Section 7.1, Eq. (45)"
review: draft
---

Let $\mathcal{P}$ be a class of distributions over examples, $\mathcal{F}$ a [[Hypothesis class|hypothesis class]], and $\ell$ a loss on a prediction and a label. The triple $(\ell,\mathcal{P},\mathcal{F})$ satisfies the **strong $\gamma$-central condition** for a parameter $\gamma>0$ when there is a comparator selection function $\psi$ assigning to every $P\in\mathcal{P}$ a predictor $\psi(P)\in\mathcal{F}$ such that

$$\mathbb{E}_{P}\mathbb{E}_{f\sim\Pi}\bigl[\exp\bigl(\gamma\left(\ell_{\psi(P)}(x,y)-\ell_{f}(x,y)\right)\bigr)\bigr]\le 1$$

for every $P\in\mathcal{P}$ and every probability distribution $\Pi$ on $\mathcal{F}$. When the class $\mathcal{P}$ is a single fixed distribution and one $\mathcal{F}$-optimal predictor $f_{\mathcal{F}}$ — a predictor whose population risk is the baseline of the [[Excess risk]] — satisfies the inequality against every $f\in\mathcal{F}$, the condition is written for $f_{\mathcal{F}}$ and is equivalent to requiring $\mathbb{E}_{P}[\exp(\gamma(\ell_{f_{\mathcal{F}}}(x,y)-\ell_{f}(x,y)))]\le 1$ for every $f\in\mathcal{F}$.

```quote
Let $\eta>0$ and $\varepsilon\geq 0$. We say that $(\ell,\mathcal{P},\mathcal{F})$ satisfies
the $\eta$-central condition up to $\varepsilon$ if
there exists a
comparator selection function $\phi\colon\mathcal{P}\rightarrow\mathcal{F}$ such that

$\displaystyle\E_{Z\sim P}\E_{f\sim\Pi}\left[e^{\eta\left(\ell_{\phi(P)}(Z)-\ell_{f}(Z)\right)}\right]\leq e^{\eta\varepsilon}\qquad\text{for all \(P\in\mathcal{P}\) and distributions \(\Pi\in\Delta(\mathcal{F})\).}$ (12)

If it satisfies the $\eta$-central condition up to $0$, we say that
the strong $\eta$-central condition or simply the
$\eta$-central condition holds.
```

> [!notation]
> - $\gamma$ — the parameter of the central condition, a positive real number. The source writes it `\eta`; the wiki uses $\eta$ for the learning rate.
> - $\psi$ — the comparator selection function that assigns an $\mathcal{F}$-predictor to each distribution in $\mathcal{P}$. The source writes it `\phi`.
> - $\mathcal{P}$ — the class of probability distributions over examples on which the condition is required to hold.
> - $\Pi$ — a probability distribution on the hypothesis class $\mathcal{F}$.
> - $P$ — a probability distribution of examples in the class $\mathcal{P}$.

## Remarks

- The source's Definition 3.4 is stated up to a nonnegative slack; the strong central condition is the case of zero slack. Its general form allows a mixture $\Pi$ over predictors, while for a single fixed distribution and a fixed comparator it reduces to the inequality along each $f\in\mathcal{F}$ displayed above.
- The condition is one-sided: it controls the upper tail of the negated excess loss $\ell_{f_{\mathcal{F}}}-\ell_f$ through its exponential moment, and it is not symmetric in $f$ and the comparator. Its bounded-loss equivalence with the [[Bernstein condition]] is stated by the source as Theorem 5.41.
- The condition restricts the joint setup of the distribution of examples, the hypothesis class and the loss, which is why its `axis` names `data`, `target`, `architecture` and `objective` together. It is a property of the decision problem, not a separate assumption on one part alone.

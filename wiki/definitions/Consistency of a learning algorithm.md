---
type: definition
kind: property
summary: A learning algorithm is consistent when the risk of what it returns converges in probability to the best risk in its function class.
source: "[[vonluxburg2008statistical]]"
locator: "Definition 1"
review: draft
---

Let $\mathcal{F}$ be a function class, let $\mathcal{D}$ be a distribution over inputs and labels, and for each $n$ let $f_n \in \mathcal{F}$ be the function that a learning algorithm returns on a sample of $n$ examples drawn independently from $\mathcal{D}$. The algorithm is **consistent** with respect to $\mathcal{F}$ and $\mathcal{D}$ if, for every $\varepsilon > 0$, the probability that $R(f_n)$ exceeds $\inf_{f \in \mathcal{F}} R(f)$ by more than $\varepsilon$ tends to zero as $n \to \infty$:

$$\mathbb{P}\Bigl( R(f_n) - \inf_{f \in \mathcal{F}} R(f) > \varepsilon \Bigr) \to 0 .$$

```quote
Let $(X_{i},Y_{i})_{i\in\mathbb{N}}$ be an infinite sequence of training
points which have been drawn independently from some probability distribution
$P$. Let $\ell$ be a loss function. For each $n\in\mathbb{N}$, let $f_{n}$
be a classifier constructed
by some learning algorithm on the basis of the first $n$ training
points. [...] The learning algorithm is called consistent with respect to $\mathcal{F}$ and $P$
if the risk $R(f_{n})$ converges in probability to the risk
$R(f_{\mathcal{F}})$ of the best classifier in $\mathcal{F}$, that is for all
$\varepsilon>0$,
```

> [!notation]
> - $\varepsilon$ — the accuracy of consistency: the risk of the returned function has to come within it of the best risk in the class, with probability tending to one.

## Remarks

- The source writes the best risk in the class as $R(f_{\mathcal{F}})$, for the function $f_{\mathcal{F}}$ that attains it; this wiki writes $\inf_{f \in \mathcal{F}} R(f)$, which needs no name for a minimizer that may not exist.
- The definition is for one distribution $\mathcal{D}$. A stronger property, which the source calls universal consistency, asks for consistency for every distribution at once.
- The source defines consistency for a classifier; nothing in the definition uses the binary labels, and it applies to any function class and any loss.

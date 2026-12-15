---
type: definition
kind: procedure
summary: "The classifier that returns the class a base classifier assigns most often to independent Gaussian-noised copies of an input."
axis: algorithm
source: "[[cohen2019certified]]"
locator: "Section 3, Eq. (1)"
review: draft
---

Let $f:\mathbb{R}^d \to \mathcal{Y}$ be any deterministic or random base classifier and let $\sigma > 0$. The **Gaussian smoothing** of $f$ at noise level $\sigma$ is the classifier $g$ on $\mathbb{R}^d$ that returns, at an input $x$, the class that $f$ returns with the largest probability when an independent isotropic Gaussian noise vector is added to $x$:

$$g(x) = \arg\max_{c \in \mathcal{Y}} \mathbb{P}\bigl(f(x + \xi) = c\bigr), \qquad \xi \sim \mathcal{N}(0, \sigma^2 I).$$

Equivalently, $g(x)$ is the class whose pre-image under $f$ has the largest probability measure under $\mathcal{N}(x,\sigma^2 I)$. The behavior of $g$ when the maximum is not unique is left unspecified. The noise level $\sigma$ is a hyperparameter of the smoothed classifier and does not change with the input.

> [!notation]
> - $\xi$ — the Gaussian noise vector added to the input, drawn from $\mathcal{N}(0, \sigma^2 I)$.
> - $g$ — the smoothed classifier built from the base classifier $f$ at noise level $\sigma$.
> - $c$ — a class in the label space $\mathcal{Y}$.

```quote
Consider a classification problem from $\mathbb{R}^{d}$ to classes $\mathcal{Y}$. As discussed above, randomized smoothing is a method for constructing a new, “smoothed” classifier $g$ from an arbitrary base classifier $f$.
When queried at $x$, the smoothed classifier $g$ returns whichever class the base classifier $f$ is most likely to return when $x$ is perturbed by isotropic Gaussian noise:

$\displaystyle g(x)$
$\displaystyle=\argmax_{c\in\mathcal{Y}}\;\mathbb{P}(f(x+\varepsilon)=c)$

(1)

$\displaystyle\text{where }\;\varepsilon$
$\displaystyle\sim\mathcal{N}(0,\sigma^{2}I)$

An equivalent definition is that $g(x)$ returns the class $c$ whose pre-image $\{x^{\prime}\in\mathbb{R}^{d}:f(x^{\prime})=c\}$ has the largest probability measure under the distribution $\mathcal{N}(x,\sigma^{2}I)$.
The noise level $\sigma$ is a hyperparameter of the smoothed classifier $g$ which controls a robustness/accuracy tradeoff; it does not change with the input $x$.
```

## Remarks

- The source writes the noise vector as `\varepsilon`; this note writes it $\xi$, since the wiki uses that letter for a perturbation radius. The quote keeps the source's letter.
- The smoothing is a procedure that produces a new classifier from any base classifier; it places no restriction on the architecture or training of the base classifier. It is the prediction rule of randomized smoothing, and the source calls it Gaussian smoothing or randomized smoothing with Gaussian noise.

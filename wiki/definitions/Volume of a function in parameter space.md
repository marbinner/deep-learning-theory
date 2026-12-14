---
type: definition
kind: quantity
summary: The measure, under a distribution over a model's parameters, of the parameters that compute a given function; the probability that random parameters compute it.
source: "[[mingard2021sgd]]"
locator: "Section 2.1, Eq. (1)"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let $P_{\mathrm{par}}$ be a distribution over the parameters of a model with [[Parameter-function map|parameter-function map]] $\mathcal{M}$. The **volume of a function** $f$ in parameter space is the measure of the set of parameters that compute it,

$$V(f) = \mathbb{P}_{\theta \sim P_{\mathrm{par}}}\bigl( \mathcal{M}(\theta) = f \bigr),$$

the probability that parameters drawn from $P_{\mathrm{par}}$ compute $f$. It is a volume in the sense that it is the size of the region of parameter space that maps to $f$, measured by $P_{\mathrm{par}}$ rather than by the Lebesgue measure.

```quote
Given a distribution $P_{\textrm{par}}(\theta)$ over the parameters, we define the $P(f)$ over functions as [...] where $\mathbbm{1}$ is an indicator function ($1$ if its argument is true, and $0$ otherwise). This is the probability that the model expresses $f$ upon random sampling of parameters over a parameter initialisation distribution $P_{\textrm{par}}(\theta)$, which is typically taken to have a simple form such as a (truncated) Gaussian.
```

> [!notation]
> - $V(f)$ — the volume of the function $f$ in parameter space: the probability that random parameters compute it.
> - $P_{\mathrm{par}}$ — the distribution over the parameters from which the volume is measured, usually the initialization distribution.

## Remarks

- The source writes the volume as `P(f)` and calls it the prior probability of the function; this note writes $V(f)$ because the letter P is used for the probability of an event in this wiki.
- The volume is a property of the parameter-function map and the distribution $P_{\mathrm{par}}$, and not of the training set. The source reports that for reasonable choices of $P_{\mathrm{par}}$ its exact form does not change the volume much for ReLU networks (Section 2.1, citing Valle-Pérez et al. 2018).
- When $P_{\mathrm{par}}$ is the initialization distribution, the volume is the probability that an untrained network computes $f$ before any training.

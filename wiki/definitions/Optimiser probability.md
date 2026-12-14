---
type: definition
kind: quantity
summary: The probability, over the initialization, that an optimiser run on a training sample returns parameters that compute a given function.
source: "[[mingard2021sgd]]"
locator: "Section 2.3, Eq. (3)"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let an optimiser start from parameters drawn from an initialization distribution, run on the training sample $S$ until a stopping rule is met, and return the parameters it reaches. The **optimiser probability** of a function $f$ is the probability, over the initialization, that the returned parameters compute $f$ under the [[Parameter-function map|parameter-function map]]:

$$P_{\mathrm{opt}}(f \mid S) = \mathbb{P}_{\theta_0 \sim P_{\mathrm{init}}}\bigl( \mathcal{M}(\theta_S) = f \bigr),$$

where $\theta_0$ is the initial parameter vector and $\theta_S$ the vector the optimiser returns after training on $S$. It measures the size of the set of initializations from which the optimiser reaches $f$.

```quote
But DNNs are not normally trained by randomly sampling parameters: They are trained by an optimiser. The probability that the optimiser OPT (e.g. SGD) finds a function $f$ with zero error on $S$ can be defined as: [...] where $P_{\textrm{OPT}}(\theta_{t}|\theta_{i},S)$ denotes the probability that OPT, initialised with parameters $\theta_{i}$ on a DNN, converges to parameters $\theta_{f}$ when training is halted after the first epoch where zero classification error is achieved on $S$
```

> [!notation]
> - $P_{\mathrm{opt}}(f \mid S)$ — the probability that the optimiser, run on the sample $S$, returns a function $f$.
> - $P_{\mathrm{init}}$ — the distribution over the initial parameters.

## Remarks

- The source writes this probability as `P_OPT(f|S)` and calls the set of initializations that reach $f$ its basin of attraction; the note writes $P_{\mathrm{opt}}$ because the optimiser is not fixed by the definition.
- The stopping rule is part of the definition: the source halts training at the first epoch with zero classification error on $S$, and a different rule defines a different probability.

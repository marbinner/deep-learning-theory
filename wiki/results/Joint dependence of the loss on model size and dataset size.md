---
type: result
summary: The joint dependence of the loss on model size and dataset size is fitted by one equation in which the excess loss from overfitting depends on the two mainly through the ratio of a power of the model size to the dataset size.
rigor: empirical
provenance: published
source: "[[kaplan2020scaling]]"
locator: "Eqs. (1.5), (4.3) and (4.4)"
uses: ["[[Power-law scaling of the loss with parameters, data and compute]]"]
about: ["[[Neural scaling laws]]"]
review: draft
---

The joint dependence of the test loss on the number $p$ of non-embedding parameters and the dataset size $n$ is fitted by

$$R(p,n) = \left[\left(\frac{u}{p}\right)^{\alpha_p/\alpha_n} + \frac{v}{n}\right]^{\alpha_n},$$

for constants $u > 0$ and $v > 0$ that depend on the tokenizer.

with the exponents of [[Power-law scaling of the loss with parameters, data and compute]]. Two consequences are stated by the paper. First, the excess loss from overfitting, $R(p,n)/R(p,\infty) - 1$, depends on $p$ and $n$ mainly through the combination $p^{\alpha_p/\alpha_n}/n$, so that every eightfold increase in model size needs about fivefold more data to avoid a penalty. Second, to keep the loss within the run-to-run variation of about $0.02$ of its converged value, the dataset size must satisfy $n \gtrsim (5 \times 10^3)\, p^{0.74}$.

> [!notation]
> - $u$ — the parameter scale of the joint law, in parameters.
> - $v$ — the data scale of the joint law, in tokens.

## Method

The form is fitted to the same language models as [[Power-law scaling of the loss with parameters, data and compute]], with $10\%$ dropout and early stopping when the test loss stops falling. The four fitted parameters are $\alpha_p = 0.076$, $\alpha_n = 0.103$ and the two scales $u$ and $v$, whose values depend on the tokenizer. The fit is good except for the runs whose dataset was reduced by a factor of $1024$, to about $2 \times 10^7$ tokens, where an epoch is 40 parameter updates.

## Remarks

- The paper derives the form from three principles: a change of vocabulary rescales the loss by an overall factor; fixing one of $p$ and $n$ and sending the other to infinity must give the corresponding single-variable law; and the loss must be analytic at $n = \infty$, so that it has an expansion in integer powers of $1/n$. The paper calls the third principle "significantly weaker" in its theoretical support than the first two.
- The asymmetry between $p$ and $n$ in the equation comes from the third principle: a symmetric form in the two exponents would not have an expansion in integer powers of $1/n$.
- The paper conjectures that the same functional form may describe the trained log-likelihood of other generative modeling tasks.

---
type: assumption
summary: Each training stage fits its dataset with the squared loss plus a ridge penalty towards the previous stage's parameters, the two stages run in opposite orders.
axis: objective
source: "[[yu2025impossibility]]"
locator: "Section 3"
review: draft
---

Training runs in two stages on two datasets $S_A$ and $S_B$ whose inputs are drawn independently from different continuous distributions, with a fixed penalty strength $\mu > 0$ per stage. Each stage fits its dataset with the squared loss plus a ridge penalty towards the parameters of the previous stage:

$$\mathcal{L}(\theta; X, y, \theta_{\mathrm{prev}}, \mu) = \lVert X\theta - y \rVert^2 + \mu \lVert \theta - \theta_{\mathrm{prev}} \rVert^2.$$

The two models of the theorem that [[yu2025impossibility]] prove are $\theta_{AB}$ and $\theta_{BA}$: the same two stages run in the two orders, both started from $\theta_0 = 0$.

> [!notation]
> - $A$ — the label of the first stage and of the first training order, a subscript of the parameters: $\theta_{AB}$ is trained on $S_A$ then on $S_B$. The label of the second stage, written `B` in the source, is a subscript that carries no separate meaning.
> - $\mu$ — the strength of the proximal ridge penalty of one stage, as displayed above.

```quote
We assume two training datasets $S_{A}=(X_{A},y_{A})$ and $S_{B}=(X_{B},y_{B})$, where $X_{A}$ and $X_{B}$ are independently drawn from different, continuous distributions. Each training stage fits a different dataset with ridge regression loss regularized towards the previous iterate

$\mathcal{L}(\theta;X,y,\theta_{\mathrm{prev}},\mu)=\;\|X\theta-y\|_{2}^{2}+\mu\|\theta-\theta_{\mathrm{prev}}\|_{2}^{2}$

Consider models $\theta_{AB}$ and $\theta_{BA}$ initialized at $\theta_{0}=0$ and trained from opposite stage orders.
```

## Remarks

- The penalty ties each stage to the previous one, so the final parameters depend on the order of the stages even though both models have seen the same two datasets. With $\mu \to \infty$ the second stage cannot move at all; with $\mu \to 0$ the stages decouple.
- The source states this setting in Section 3 before its Theorem 3.1; the quote is that setting, not the theorem itself.
- The theorem is about linear regression; the source's experiments run the same staged training on language models with LoRA fine-tuning, where the penalty plays a similar but not identical role.

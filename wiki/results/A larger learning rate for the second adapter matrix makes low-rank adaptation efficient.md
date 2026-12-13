---
type: result
kind: proposition
rigor: proved
provenance: published
source: "[[hayou2024lora]]"
locator: "Propositions 1 and 2"
summary: In a linear model with a rank-one adapter, one learning rate for both factors cannot make both contribute at order one, while a much larger rate for the second factor can.
assumes: ["[[Linear predictor]]", "[[Input coordinates of order one]]", "[[One adapter factor is zero at initialization]]", "[[Squared loss]]", "[[Gradient descent (definition)]]", "[[Width tending to infinity]]"]
models: ["[[Linear regression]]"]
architectures: []
about: ["[[Low-rank adaptation]]"]
review: draft
---

Consider the [[linear predictor]]

$$f(x) = (w^\star + \gamma a)^\top x ,$$

with $w^\star \in \mathbb{R}^m$, $\gamma \in \mathbb{R}$ and $a \in \mathbb{R}^m$, so that the adapter $\gamma a^\top$ has rank one. Finetune it by [[gradient descent (definition)|gradient descent]] on the [[squared loss]] of one sample, from an initialization with one adapter factor zero ([[One adapter factor is zero at initialization]]), with input coordinates of order one ([[Input coordinates of order one]]) and with the width tending to infinity ([[Width tending to infinity]]). Write $\delta^1_t$ for the part of the change in $f_t(x)$ at step $t$ that comes from the update of $a$ with $\gamma$ held fixed, and $\delta^2_t$ for the part that comes from the update of $\gamma$ with $a$ held fixed.

If both factors use the same learning rate, and that rate is any power of the width, then for no $t > 0$ are both $\delta^1_t$ and $\delta^2_t$ of order one. If instead the learning rate of $a$ is of order the inverse of the width and the learning rate of $\gamma$ is of order one, then $\delta^1_t$, $\delta^2_t$ and the product term $\delta^3_t$ are of order one for every $t > 1$.

```quote
Assume that LoRA weights are initialized with Init[1] or Init[2] and trained with gradient descent with learning rate $\eta=\Theta(n^{c})$ for some $c\in\mathbb{R}$. Then, it is impossible to have $\delta_{t}^{i}=\Theta(1)$ for $i\in\{1,2\}$ for any $t>0$, and therefore, fine-tuning with LoRA in this setup is inefficient. [...] In the case of model (2), with $\eta_{a}=\Theta(n^{-1})$ and $\eta_{b}=\Theta(1)$, we have for all $t>1$, $i\in\{1,2,3\}$, $\delta_{t}^{i}=\Theta(1)$.
```

> [!notation]
> - $a$ — the first adapter factor, a vector in $\mathbb{R}^m$.
> - $\gamma$ — the second adapter factor, a scalar.
> - $\delta_t$ — the change in the output at step $t$; $\delta^1_t$, $\delta^2_t$ and $\delta^3_t$ are its three terms, the first from updating $a$, the second from updating $\gamma$, and the third from updating both.

## Proof

The source proves both propositions in Appendix A. For the first, it writes the change in the output as the sum of three terms, two linear in the learning rate and one quadratic, and shows that with one learning rate no choice of its scaling makes both linear terms of order one: the conditions on the two terms and on the output cannot hold together. For the second, it solves the same conditions with two learning rates and finds that the first of order the inverse of the width and the second of order one satisfy them, and that the product term is then also of order one.

## Remarks

- The paper writes the width as `n`, the adapter rank as `r`, the two factors as `a` and `b` (this note writes the second as $\gamma$ because $b$ is a bias vector in the wiki's notation), and the learning rates as `\eta_a` and `\eta_b`; this note writes the width as $m$.
- The statement is about a rank-one adapter in a linear model and about the order of the changes as the width grows, not about the value of the loss or the accuracy at finite width.
- The paper extends the conclusion to general architectures and to Adam in Section 4, whose Theorem 1 it labels informal and whose proof it calls non-rigorous, and says the results of that section are of physics-level rigor.
- The paper's condition on the label of the single sample is not stated; the analysis uses a sample whose output change is of order one, and the statement here records no condition on the target.

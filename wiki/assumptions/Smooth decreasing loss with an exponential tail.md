---
type: assumption
summary: The loss decreases smoothly to zero and its negative derivative decays like an exponential, as the logistic and exponential losses do.
axis: objective
source: "[[soudry2018implicit]]"
locator: "Assumptions 2 and 3, Definition 2"
review: draft
---

Write the loss on one example, as a function of the margin $u$, as $\psi(u)$. The loss is **smooth, decreasing and has an exponential tail** if it is positive, differentiable and strictly decreasing to zero, with a $\beta$-Lipschitz derivative, with $\limsup_{u\to-\infty} \psi'(u) < 0$, and if $-\psi'$ has a tight exponential tail: there are positive constants $c$, $a$, $\mu_+$, $\mu_-$, $u_+$ and $u_-$ such that

$$-\psi'(u) \le c \left(1 + \exp(-\mu_+ u)\right) \exp(-a u) \quad \text{for } u > u_+,$$

$$-\psi'(u) \ge c \left(1 - \exp(-\mu_- u)\right) \exp(-a u) \quad \text{for } u > u_- .$$

The logistic loss $\psi(u) = \log(1 + \exp(-u))$ satisfies the whole condition with $a = c = 1$. The exponential loss $\psi(u) = \exp(-u)$ satisfies the exponential tail with $a = c = 1$, but it has no global $\beta$-smoothness parameter; the source treats it with the local smoothness bound $\eta < 1 / \mathcal{L}(w_0)$.

> [!notation]
> - $\psi$ — the margin loss, a function of the margin $u$ of one example.
> - $u$ — the margin of one training example.
> - $\beta$ — the Lipschitz constant of the derivative of $\psi$.
> - $c$ — the constant multiplying the exponential tail.
> - $a$ — the rate of the exponential tail.
> - $\mu_+$, $\mu_-$ — the rates of the two corrections to the exponential tail.
> - $u_+$, $u_-$ — the margins beyond which the two bounds hold.

## Remarks

- The source writes the margin loss as `\ell(u)`; this page uses $\psi$, because the wiki writes $\ell$ for the loss of a prediction and a label.
- The exponential tail is what makes the gradient concentrate on the examples with the smallest margin. A loss with a polynomial tail does not produce the same limit direction, as the source discusses.

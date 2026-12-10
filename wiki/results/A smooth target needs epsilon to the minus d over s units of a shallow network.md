---
type: result
summary: A shallow network with a smooth activation needs of order epsilon to the minus d over s units for uniform error epsilon on the Sobolev ball in d dimensions, and no method that knows only the class does better.
rigor: proved
kind: theorem
provenance: published
source: "[[poggio2017why]]"
locator: "Theorem 1"
assumes: ["[[Target in the unit ball of a Sobolev space]]", "[[Two-layer network (definition)]]", "[[Smooth non-polynomial activation]]"]
independent-of: [data, initialization, objective, algorithm, regime]
quantity: ["[[Approximation error (definition)]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Approximation rates]]", "[[Curse of dimensionality]]"]
review: draft
---

Let the target $f^\star$ lie in the [[Target in the unit ball of a Sobolev space|unit ball of the Sobolev space]] $\mathcal{W}^{s,\infty}([0,1]^d)$ of order $s$, and let $\varepsilon \in (0,1)$. A [[Two-layer network|shallow network]] with a [[Smooth non-polynomial activation|smooth non-polynomial activation]] and $O(\varepsilon^{-d/s})$ units reaches [[Approximation error (definition)|uniform error]] at most $\varepsilon$ on each target in the ball, with the weights depending on the target. The number of units is of order $\varepsilon^{-d/s}$ and is the best possible among reasonable methods that know only that the target lies in the ball.

```quote
Let $\sigma:\R\to\R$ be infinitely differentiable, and not a polynomial. For $f\in W_{m}^{n}$ the complexity of shallow networks that provide accuracy at least $\epsilon$ is $$N={\cal O}(\epsilon^{-n/m})\,\,and\,\,is\,\,the\,\,best\,\,possible.$$ [...] The estimate of Theorem 1 is the best possible if the only a priori information we are allowed to assume is that the target function belongs to $f\in W_{m}^{n}$. The exponential dependence on the dimension $n$ of the number $\epsilon^{-n/m}$ of parameters needed to obtain an accuracy ${\cal O}(\epsilon)$ is known as the curse of dimensionality.
```

> [!notation]
> - $\varepsilon$ — the accuracy to which the network approximates the target.

## Proof

Theorem 1 of [[poggio2017why]], stated in its Section 3.3. The upper bound rests on the approximation of polynomials of total or coordinatewise degree below a bound in $d$ variables by the span of a number of units that grows as a power of the degree, each of the form $x \mapsto \varphi(w^\top x + b)$, with $\varphi$ smooth and non-polynomial, so a target with $s$ bounded derivatives is reached with $O(\varepsilon^{-d/s})$ units; the source attributes it to an earlier theorem, which its note quotes. The lower bound is the one of the nonlinear widths of the class: the source's note says that the width results imply that the estimate is the best possible among reasonable methods of approximating arbitrary functions in the class.

## Remarks

- The source counts the parameters of a shallow network, and it writes the dimension as `n` and the order of smoothness as `m`; here they are $d$ and $s$, because $n$ is the number of samples throughout this wiki. With $d$ inputs the number of parameters is the number of units times $d+2$, so the order in the accuracy is the same either way.
- The source's class `W_m^n` bounds the function and the sum of the suprema of its derivatives up to the order; here it is the unit ball of the Sobolev space, which bounds the largest of those suprema. The two norms differ by a factor that depends on the order and the dimension, which the constant of the rate absorbs, and the exponent is the same.
- The statement is about the existence of weights for a target and not about training, and the lower bound is about methods that know only the class: a method that uses more about the target, such as a deep architecture matched to its composition, is not covered by it. [[Deep ReLU networks approximate a Sobolev target with weights of order epsilon to the minus d over s]] is the corresponding construction for the ReLU, with the depth stated.
- The exponential dependence on the dimension of the number of parameters is what the source calls the curse of dimensionality; [[Curse of dimensionality]] is the article on it.

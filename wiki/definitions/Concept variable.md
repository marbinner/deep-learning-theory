---
type: definition
kind: object
summary: A factor of variation of the output that can be changed in isolation, formalised as a binary latent variable caused by the context and causing the output token.
source: "[[park2023linear]]"
locator: "Section 2.1"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

A **concept variable** $c$ is a latent variable that is caused by the context and that acts as a cause of the output token, restricted here to two values, $0$ and $1$, with an order between them—for example, male to female, or English to French. Each concept variable defines a set of counterfactual output pairs $\{v(0), v(1)\}$ that differ only in the value of $c$: the tokens "king" and "queen" are one such pair for the concept male to female, and "roi" and "reine" are another.

Two concepts $c$ and $c'$ are **causally separable** when the output token is well defined for each of the four combinations of their values, that is, when the two concepts can be varied freely and in isolation. The concepts English to French and male to female are causally separable; English to French and English to Russian are not.

```quote
Intuitively, a concept is any factor of variation that can be changed in isolation. [...] Following Wang et al. (2023), we formalize this idea by taking a concept variable $W$ to be a latent variable that is caused by the context $X$, and that acts as a cause of the output $Y$. [...] Each concept variable $W$ defines a set of counterfactual outputs $\{Y(W=w)\}$ that differ only in the value of $W$. [...] We say that two concepts $W$ and $Z$ are causally separable if $Y(W=w,Z=z)$ is well-defined for each $w,z$.
```

> [!notation]
> - $c$ — a concept variable.
> - $v$ — a token of the vocabulary.

## Remarks

The source writes `W` and `Z` for concept variables and `X`, `Y` for the context and the output token. This note writes $c$ and $c'$ because $W$ is a layer's weight matrix in this wiki's notation, and $v$ because `Y` would suggest a numerical label.

The source restricts attention to binary concepts and assumes that the value of a concept can be read off deterministically from the sampled output. Both restrictions are part of the definition here. The ordering between the two values makes the sign of a direction meaningful: the direction of female to male is the opposite of the direction of male to female.

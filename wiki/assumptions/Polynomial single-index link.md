---
type: assumption
summary: The link function of the single-index target is a polynomial of one real variable, so its Hermite expansion is finite.
axis: target
source: "[[arnaboldi2024repetita]]"
locator: "Theorem 3"
models: ["[[Single-index models]]"]
review: draft
---

The target is a single-index model on Gaussian inputs whose link function $h^\star$ is a polynomial function of one real variable. Its Hermite expansion is then finite, starting at the [[Information exponent (definition)|information exponent]] and ending at its degree.

```quote
Assume that $h^{\star}$ is a polynomial function. Then the Polynomial Generative Information exponent of $h^{\star}$ is always at most 2, and is equal to 1 whenever $h^{\star}$ is not even.
```

> [!notation]
> - $h^\star$ — the polynomial link function of the single-index target.

## Remarks

- The source writes the link as $h^\star$ in the single-index section. The wiki's [[Multi-index model (definition)]] writes the link of a single-index target as `g`; this condition is often cited for that link.
- The condition is used in both [[arnaboldi2024repetita]] and [[lee2024neural]]. The latter's Assumption 1 writes the expansion explicitly from the first non-zero Hermite degree to the degree of the link.
- A polynomial link can have information exponent larger than two, but its polynomial generative exponent is at most two by the source's theorem.

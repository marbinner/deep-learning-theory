---
type: result
summary: For a polynomial single-index link, the polynomial generative exponent is at most two and equals one whenever the link is not even.
rigor: proved
kind: theorem
provenance: published
source: "[[arnaboldi2024repetita]]"
locator: "Theorem 3"
assumes: ["[[Polynomial single-index link]]", "[[Isotropic Gaussian covariates]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
uses: ["[[Polynomial generative exponent]]"]
models: ["[[Single-index models]]"]
about: ["[[Data reuse in multi-index learning]]"]
review: draft
---

Let $h^\star$ be the polynomial link function of a single-index target on standard Gaussian inputs. Its polynomial generative exponent is at most $2$, and it equals $1$ whenever $h^\star$ is not even, that is, whenever $h^\star(-z) \ne h^\star(z)$ for some $z$.

```quote
Assume that $h^{\star}$ is a polynomial function. Then the Polynomial Generative Information exponent of $h^{\star}$ is always at most 2, and is equal to 1 whenever $h^{\star}$ is not even.
```

## Proof

The source proves the theorem in Appendix C.2 by splitting the polynomial into its even and odd parts. If the odd part is non-zero, large odd powers of the link have non-zero Gaussian inner product with $x$ because the Gaussian moments grow faster than any power, so a polynomial transformation of the link has a non-zero first Hermite coefficient. If the odd part is zero, the same argument with $x^2-1$ and large powers of the even part gives a non-zero second Hermite coefficient.

> [!notation]
> - $h^\star$ — the polynomial link function of the single-index target.

## Remarks

- For an even polynomial link the exponent can be two: the second Hermite polynomial is the example the source uses in its numerical illustration. For an odd link, or any link that is not even, the first Hermite coefficient after an appropriate polynomial transformation is non-zero.
- The exponent is defined by an expectation over a standard Gaussian variable (Definition 2), so the result assumes Gaussian inputs. It is about the polynomial generative exponent of the link function alone and does not mention the network, the initialization or the training algorithm; hence the `independent-of` list.
- The source writes the link as $h^\star$ and the exponent as $\ell_p^\star$; this note keeps $h^\star$ and links the definition of the exponent.

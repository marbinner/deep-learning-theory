---
type: definition
kind: procedure
aliases: ["LEACE", "LEAst-squares concept erasure"]
summary: The closed-form affine erasure that de-means and whitens a representation, projects out the directions correlated with the concept, and subtracts the result from the representation.
axis: algorithm
source: "[[belrose2023leace]]"
locator: "Theorems 4.2 and 4.3, Eq. (1)"
review: draft
---

Let $x \in \mathbb{R}^d$ be a representation with mean $\mu = \mathbb{E}[x]$ and covariance matrix $\Sigma$, and let $z \in \mathbb{R}^k$ be a jointly distributed concept label vector. Write $\Sigma_{xz} = \operatorname{Cov}(x, z)$, let $A = (\Sigma^{1/2})^{+}$ be the pseudoinverse of the positive semi-definite square root of $\Sigma$, and let $\Pi_{A\Sigma_{xz}}$ be the orthogonal projection matrix onto the column space of $A \Sigma_{xz}$. The **least-squares concept erasure** transformation is

$$r_{\mathrm{LEACE}}(x) = x - A^{+} \Pi_{A\Sigma_{xz}} A (x - \mu).$$

```quote
Putting together Theorems 4.2 and 4.3 and rearranging, we arrive at the LEACE formula: [...] $\displaystyle r_{\mathrm{LEACE}}(\boldsymbol{x})$ $\displaystyle=\boldsymbol{x}-\mathbf{W}^{+}\mathbf{P}_{\mathbf{W}\mathbf{\Sigma}_{{\mathrm{X}}{\mathrm{Z}}}}\mathbf{W}\big(\boldsymbol{x}-\mathbb{E}[{\mathrm{X}}]\big)$
```

> [!notation]
> - $z$ — the random vector of concept labels, taking values in $\mathbb{R}^k$.
> - $\mu$ — the mean $\mathbb{E}[x]$ of the representation.
> - $A$ — the whitening matrix $(\Sigma^{1/2})^{+}$, the pseudoinverse of the positive semi-definite square root of $\Sigma$.
> - $\Pi_{A\Sigma_{xz}}$ — the orthogonal projection matrix onto the column space of $A\Sigma_{xz}$.
> - $r_{\mathrm{LEACE}}$ — the least-squares concept erasure transformation.

## Remarks

- The source writes the whitening matrix as `W` and the projection as `\mathbf{P}_{\mathbf{W}\mathbf{\Sigma}_{{\mathrm{X}}{\mathrm{Z}}}}`; this note writes $A$ and $\Pi_{A\Sigma_{xz}}$ because the wiki reserves $W$ for a weight matrix. The source writes the representation as `X` and the concept labels as `Z`.
- The source notes that $r_{\mathrm{LEACE}}$ is generally an oblique projection, not an orthogonal one: $\Pi_{A\Sigma_{xz}}$ is a projection in whitened space, and unwhitening makes the combined map oblique in the original space (Section 4.2).
- Theorem 4.2 states the centered version without a bias term, and Theorem 4.3 adds the bias that produces the mean-preserving formula above.

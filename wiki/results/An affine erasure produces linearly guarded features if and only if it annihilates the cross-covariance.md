---
type: result
summary: An affine transformation of a representation is linearly guarded if and only if every column of its cross-covariance with the concept labels lies in the null space of the linear part.
rigor: proved
kind: theorem
provenance: published
source: "[[belrose2023leace]]"
locator: "Theorem 4.1"
assumes: ["[[Representation with finite first moment]]", "[[One-hot concept labels with positive class probability]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
shows: ["[[Linear guardedness]]"]
review: draft
---

Let $x \in \mathbb{R}^d$ have a finite first moment and $z \in \{0,1\}^k$ be a jointly distributed one-hot concept label vector with every class of positive probability. For an affine function $r(x) = P x + c$ with matrix $P \in \mathbb{R}^{d \times d}$ and vector $c \in \mathbb{R}^d$, the edited representation $r(x)$ [[Linear guardedness|linearly guards]] $z$ if and only if the columns of the cross-covariance matrix $\Sigma_{xz} = \operatorname{Cov}(x, z)$ are contained in the null space of $P$.

```quote
Let ${\mathrm{X}}$ and ${\mathrm{Z}}$ be random vectors taking values in $\mathbb{R}^{d}$ and $\mathbb{R}^{k}$ respectively, with ${\mathrm{X}}$ of finite first moment. Then given some affine function $r(\boldsymbol{x})=\mathbf{P}\boldsymbol{x}+\mathbf{b}$, the modified random vector $r({\mathrm{X}})$ linearly guards ${\mathrm{Z}}$ if and only if the columns of the cross-covariance matrix $\mathbf{\Sigma}_{{\mathrm{X}}{\mathrm{Z}}}$ are contained in the null space of $\mathbf{P}$.
```

> [!notation]
> - $r$ — an affine erasure function from a representation to an edited representation.
> - $P$ — the linear-part matrix of an affine erasure function, of size $d \times d$.
> - $c$ — the bias vector of an affine erasure function, in $\mathbb{R}^d$.

## Proof

The source proves it in Section 4 from the equivalence of linear guardedness with zero cross-covariance (Theorem 3.4). Since $c$ does not affect covariance, $\operatorname{Cov}(P x + c, z) = P \Sigma_{xz}$, so the covariance is zero exactly when every column of $\Sigma_{xz}$ lies in the kernel of $P$.

## Remarks

- The theorem characterizes affine erasures only by the null space of their linear part; it leaves the range of $P$ and the bias free, so it does not pick out a unique erasure. The optimal choice is the subject of [[Least-squares concept erasure minimizes the mean squared edit among affine erasures]].
- The source notes that full-rank Spectral Attribute Removal and Mean Projection are among the methods whose linear part meets this condition (Section 4 and Appendix D).

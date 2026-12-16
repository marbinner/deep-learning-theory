---
type: assumption
summary: The representation class consists of linear maps of a fixed feature map into R^r.
axis: architecture
source: "[[saunshi2022understanding]]"
locator: "Section 4.3, Equation (8)"
review: draft
---

For a fixed feature map $\psi:\mathcal{X}\to\mathbb{R}^{D}$ of augmented views and an output dimension $r$, the representation class is

$$\mathcal{F}=\left\{f(\cdot)=M^{\top}\psi(\cdot): M\in\mathbb{R}^{D\times r}\right\}.$$

This is the class of representations **linear in fixed features**: the features $\psi$ are fixed and only the linear map is learned.

```quote
We consider a representation class that is linear in fixed features $\phi:{{\mathcal{X}}}\rightarrow\mathbb{R}^{D}$, defined as

$\displaystyle{\mathcal{F}}_{\phi}=\left\{f(\cdot)=W^{\top}\phi(\cdot)\mid W\in\mathbb{R}^{D\times d}\right\}$
```

> [!notation]
> - $\psi$ — the fixed feature map from augmented views to $\mathbb{R}^D$; the source writes `\phi`.
> - $D$ — the number of fixed features.
> - $M$ — the learned linear map from features to representation space; the source writes `W`.
> - $r$ — the output dimension of the representation; the source writes `d`.

## Remarks

- The source introduces this class to obtain transfer bounds that depend on the function class rather than only on the contrastive loss; when the fixed feature map is full rank the class contains all functions from the finite augmentation set and the bound recovers the earlier function-class-agnostic guarantee (Section 4.3 of [[saunshi2022understanding]]).
- The source also assumes the input and augmentation sets are finite in this section (see [[Finite input and label spaces]]).

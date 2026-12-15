---
type: definition
kind: property
summary: An encoder affinely identifies the latent variables when its output equals an invertible linear image of them plus a constant on the supports.
source: "[[ahuja2023interventional]]"
locator: "Theorem 4.4"
review: draft
---

Let $z \in \mathbb{R}^r$ be the latent variable of a [[Causal representation model (definition)|causal representation model]] and let $\hat z = f(x)$ be the output of an encoder on the observation $x = g(z)$. The encoder **affinely identifies** the latent when there are an invertible matrix $A \in \mathbb{R}^{r \times r}$ and a vector $c \in \mathbb{R}^r$ such that

$$\hat z = A z + c \qquad \text{for every } z \in \mathcal{Z} \cup \mathcal{Z}^{(i)}.$$

```quote
The autoencoder that solves the reconstruction identity in Eq. 3 under Constraint 4.3 achieves affine identification, i.e., $\forall z\in\mathcal{Z}\cup\mathcal{Z}^{(i)},\hat{z}=Az+c$, where $\hat{z}$ is the encoder $f$’s output, $z$ is the true latent, $A\in\mathbb{R}^{d\times d}$ is invertible and $c\in\mathbb{R}^{d}$.
```

> [!notation]
> - $A$ — the invertible matrix relating an encoder output to the true latent variable.
> - $c$ — the constant vector added to that linear image.

## Remarks

The source defines affine identification by the formula in Theorem 4.4, and writes the latent dimension as `d`, which this wiki writes $r$. The property is an equivalence relation: any two encoder outputs that each satisfy the formula with invertible matrices differ by an invertible affine transformation. It leaves open which latent coordinate corresponds to which encoder coordinate and allows rotations, scalings and shifts.

---
type: assumption
summary: The training data are all pairs of residues with their sum, one-hot encoded, and the model may use complex weights, so that the target is diagonal in the Fourier basis with equal components.
axis: [data, target]
source: "[[yarotsky2026vanishing]]"
locator: "Eq. (10), Section 4"
implies: ["[[Every entry of a tensor that is diagonal in orthonormal bases]]"]
review: draft
---

Fix a modulus $N$, the number of residues. The target is the tensor of order three whose entry at $(u, v, z)$ is one if $u + v = z \bmod N$ and zero otherwise. The model is trained on all $N^2$ pairs $(u, v)$ at every step, with nothing held out. It has complex weights, and in the complex Fourier basis the target is

$$A^\star = \sqrt{N} \sum_{r=0}^{N-1} \psi_r \otimes \psi_r \otimes \bar\psi_r , \qquad \psi_r(u) = N^{-1/2} \mathrm{e}^{2\pi \mathrm{i} r u / N} ,$$

a diagonal tensor whose $N$ components all have the size $\sqrt N$.

```quote
Over $\mathbb{C}$, (10) is exactly an equal-amplitude diagonal order-$3$ tensor in the sense of Section 2, with $\mathbf{e}_{r}^{(1)}=\mathbf{e}_{r}^{(2)}=\boldsymbol{\varphi}_{r}$, $\mathbf{e}_{r}^{(3)}=\overline{\boldsymbol{\varphi}_{r}}$, and $\lambda_{r}=\sqrt{p}$. [...] trained full-batch on all $p^{2}$ input pairs $(x,y)$; its summed squared output loss is exactly $L(U)$.
```

> [!notation]
> - $N$ — the length of each side of the tensor.
> - $u$, $v$ — the two residues that form an input pair.
> - $z$ — a residue at the output.
> - $A^\star$ — the target tensor.
> - $r$ — a frequency, from $0$ to $N-1$.
> - $\psi_r$ — the complex Fourier vector of frequency $r$; the bar on it is the complex conjugate.

## Remarks

- In [[Modular addition task]] a part of the pairs is held out. Here nothing is, so there is no test loss.
- With real weights a frequency and its negative form one block of real rank three, and the target is not diagonal in the sense used here (the source's Section 6).

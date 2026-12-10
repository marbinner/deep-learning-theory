---
type: assumption
summary: The student weights start in random directions independent of the teacher, so that their initial overlaps with the teacher units vanish as the input dimension grows.
axis: initialization
source: "[[inoue2003online]]"
locator: "Section IV"
review: draft
---

At initialization the weight vectors of the student are drawn in directions chosen at random and independently of the teacher, with norms that make the local fields of order one, so that each overlap with a teacher unit is of order $1/\sqrt{N}$:

$$r_{in}(0)=O\!\left(N^{-1/2}\right),\qquad q_{ii}(0)=O(1) .$$

The student units therefore start with no preference among the teacher units, and their initial overlaps are negligible in the limit of large input dimension.

```quote
If the direction of the initial $\bm{J}_{i}$ is chosen randomly, the size of $R_{ii}$, the correlation between $\bm{J}_{i}$ and $\bm{B}_{i}$, is $O(1/\sqrt{N})$. The initial numerical values in (IV) are defined according to these sizes.
```

> [!notation]
> - $N$ — the dimension of the inputs. Here $N$ is an input dimension, not a width.
> - $r$ — the matrix of overlaps between a student unit and a teacher unit, $r_{in}=w_i^\top w_n^\star/N$.
> - $q$ — the matrix of overlaps between two student units, $q_{ik}=w_i^\top w_k/N$.

## Remarks

- The source writes the student and teacher weight vectors as `J_i` and `B_i`, and its overlap matrices as `Q` and `R`; this note writes them $w_i$, $w_n^\star$, $q$ and $r$. In its simulation it draws each initial `J_i` from $\mathcal{N}(0, I_N/N)$, which gives an overlap `Q_{ii}` of one and `R_{in}` of order $N^{-1/2}$; those are the values of $q_{ii}$ and $r_{in}$ once the weights are written in the normalisation of this wiki, in which the local field is $w_i^\top x/\sqrt{N}$.
- [[goldt2020dynamics]] draw the initial weights of their sigmoidal networks from $\mathcal{N}(0,1)$ and normalise the local field by $1/\sqrt{N}$, which gives the same orders: $q_{ii}$ of order one and $r_{in}$ of order $N^{-1/2}$ (Section 1).
- A result that needs a specific initial distribution, and not only these orders, states the distribution in its text.

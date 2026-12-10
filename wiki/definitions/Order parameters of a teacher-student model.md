---
type: definition
kind: quantity
summary: The overlaps between the weight vectors of a student and a teacher, which fix the generalisation error of a two-layer network on Gaussian inputs.
source: "[[goldt2020dynamics]]"
locator: "Eq. (5)"
models: ["[[Teacher-student setup]]"]
review: draft
---

Let a student have $K_1$ hidden units with weight vectors $w_i$ and a teacher have $M$ hidden units with weight vectors $w_n^\star$, both in $\mathbb{R}^N$, and let each unit see the input through the local field $w_i^\top x/\sqrt{N}$. The **order parameters** of the pair are the three matrices

$$q_{ik}=\frac{w_i^\top w_k}{N},\qquad r_{in}=\frac{w_i^\top w_n^\star}{N},\qquad \tau_{nm}=\frac{w_n^{\star\top}w_m^\star}{N} .$$

$q_{ik}$ measures the overlap of the weights of two student units, $r_{in}$ the overlap of a student unit with a teacher unit, and $\tau_{nm}$ the overlap of two teacher units. With inputs drawn from $\mathcal{N}(0, I_N)$ the $K_1+M$ local fields are jointly Gaussian with covariance assembled from $q$, $r$ and $\tau$, so an average over the inputs of any function of the fields — in particular the generalisation error — is a function of the order parameters and the second-layer weights $v_i$ and $v_m^\star$ alone.

```quote
where the angled brackets $\langle\cdot\rangle$ denote an average over the
input distribution. We can make progress by realising that
$\epsilon_{g}(\theta^{*},\theta)$ can be expressed as a function of a set of
macroscopic variables, called order parameters in statistical
physics,21, 40, 41

$$Q^{\mu}_{ik}\equiv\frac{w^{\mu}_{i}w^{\mu}_{k}}{N},\quad R^{\mu}_{in}\equiv\frac{w^{\mu}_{i}w^{*}_{n}}{N}\quad\mathrm{and}\quad T_{nm}\equiv\frac{w^{*}_{n}w^{*}_{m}}{N},$$

(5)
```

> [!notation]
> - $N$ — the dimension of the inputs. Here $N$ is an input dimension, not a width.
> - $M$ — the number of hidden units of the teacher.
> - $K_1$ — the number of hidden units of the student. Here $K_1$ counts units, not a kernel.
> - $q$ — the matrix of overlaps between two student units, $q_{ik}=w_i^\top w_k/N$.
> - $r$ — the matrix of overlaps between a student unit and a teacher unit, $r_{in}=w_i^\top w_n^\star/N$.
> - $\tau$ — the matrix of overlaps between two teacher units, $\tau_{nm}=w_n^{\star\top}w_m^\star/N$.
> - $v_i$ — the second-layer weight of student unit $i$.
> - $v_m^\star$ — the output weight of the $m$-th teacher unit.

## Remarks

- The source writes the three matrices as `Q`, `R` and `T`, and collects them with the second-layer weights into one vector written `m`. This note writes them $q$, $r$ and $\tau$, because $R$ is the risk in this wiki, and does not use `m`, which is the width.
- The source indexes student units by $i,j,k$ and teacher units by $n,m$, and this note keeps that convention; $w_m^\star$ and $w_n^\star$ are the same teacher weight vector under the two indices.
- The matrix $\tau$ is fixed by the weights of the teacher and does not change during training, while $q$ and $r$ change at every step.
- The source writes the student width as `K` and the number of superfluous units as `L`; this wiki reserves both letters, so the note writes the student width as $K_1$ and the superfluous count as $L_1=K_1-M$.

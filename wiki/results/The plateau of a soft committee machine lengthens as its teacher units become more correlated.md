---
type: result
summary: The plateau of on-line learning in a soft committee machine forms around a saddle of the order-parameter equations, and it lengthens as the teacher weight vectors become more correlated.
rigor: empirical
provenance: published
source: "[[inoue2003online]]"
locator: "Sections IV and V"
models: ["[[Teacher-student setup]]"]
assumes: ["[[Isotropic Gaussian covariates]]", "[[Noiseless labels]]", "[[Soft committee machine (definition)]]", "[[Squared loss]]", "[[One-pass SGD]]", "[[Symmetric initial overlaps of the student units]]", "[[Large input dimension with a finite number of hidden units]]"]
about: ["[[Online learning dynamics in teacher-student models]]"]
review: draft
---

Consider a [[soft committee machine (definition)|soft committee machine]] with the erf activation $g(x)=\operatorname{erf}(x/\sqrt{2})$ and $K_1=M=2$ hidden units, trained on the noiseless output of a teacher by [[One-pass SGD]] on the [[Squared loss]], in the limit of large input dimension, and started from the symmetric initial condition in which the two student units have equal norms and equal overlaps with each teacher unit. The plateau of its learning curve lies around a saddle of the equations for the [[Order parameters of a teacher-student model|order parameters]], and it lengthens as the teacher's two weight vectors become more correlated: with $\kappa$ the angle between them and $\tau_{12}$ their overlap, the plateau is longer the smaller $\kappa$ is, and the source measures its length to grow roughly as $\kappa^{-3}$. The measured lengths come from integrating the order-parameter equations from that symmetric state; a separate simulation with random initial weight directions only checks the dynamics (Section IV).

```quote
We have studied the on-line learning of soft committee machines under correlated teacher hidden units. The plateau in GD is largely prolonged at about $O(\kappa^{-3})$ as the correlation of the teacher weight vectors rises, [...]
```

> [!notation]
> - $N$ — the dimension of the inputs. Here $N$ is an input dimension, not a width.
> - $M$ — the number of hidden units of the teacher.
> - $K_1$ — the number of hidden units of the student. Here $K_1$ counts units, not a kernel.
> - $g$ — the activation function of the teacher and the student.
> - $\operatorname{erf}$ — the error function, the integral of the standard normal density.
> - $\kappa$ — the angle between the two teacher weight vectors.
> - $\tau$ — the matrix of overlaps between two teacher units, $\tau_{nm}=w_n^{\star\top}w_m^\star/N$.

## Method

The source integrates the order-parameter equations for gradient descent for $K_1=M=2$ with $\tau_{11}=\tau_{22}$, from the symmetric initial condition the source states, $q_{11}(0)=q_{22}(0)=1$, $q_{12}(0)=0$, $r_{11}(0)=r_{22}(0)=10^{-2}$ and $r_{12}(0)=r_{21}(0)=0$, with learning rate $\eta=10^{-2}$ and $\tau_{12}$ varied, and measures the length of the plateau as the time during which the logarithmic derivative of the generalisation error stays above $-0.0005$ (Section IV, Figure 2). Those measured lengths, of order $\kappa^{-3}$, come from the integration. A separate simulation with $N=1000$, in which every initial student weight vector is drawn in a random direction, no longer imposes the symmetry of Eq. (53), and it checks the same dynamics (Section IV).

## Remarks

- The source also computes the angular velocity of the order parameters near the saddle, which for gradient descent is proportional to $\lambda\sin^2\kappa$ for a small angle $\lambda$ between the student weight vectors, and therefore vanishes as the student reaches the saddle. That is the analytic counterpart of the measured lengthening (Section V).
- The same paper reports that natural gradient descent does not have this plateau at a small enough learning rate, because near the saddle its angular velocity is proportional to $\lambda^{-1}$ and repels the student weight vectors instead of attracting them (Sections IV and V).
- The saddle is a consequence of the permutation symmetry of the hidden units: it is the point at which the two student units are interchangeable, and its overlap matrix has $q_{11}=q_{12}$ (Section V).
- The source writes the overlap matrices as `Q`, `R` and `T` and the angle as `\kappa`; this note writes them $q$, $r$ and $\tau$ and keeps $\kappa$.

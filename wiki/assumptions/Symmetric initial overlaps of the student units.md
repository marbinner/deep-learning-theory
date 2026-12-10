---
type: assumption
summary: The student units start interchangeable, with equal norms and equal overlaps with each teacher unit, so that the symmetry between them is preserved by the learning equations.
axis: initialization
source: "[[inoue2003online]]"
locator: "Section IV, Eq. (53)"
review: draft
---

The student units start interchangeable: their weight vectors have equal norms, each has the same overlap with each teacher unit, and the matrix of student-teacher overlaps is symmetric,

$$q_{11}(0)=q_{22}(0),\qquad r_{11}(0)=r_{22}(0),\qquad r_{12}(0)=r_{21}(0).$$

In the values the source uses for a [[soft committee machine (definition)|soft committee machine]] with $K_1=M=2$, the student-student overlap matrix is the identity and the student-teacher overlap matrix is a multiple of it,

$$q_{11}(0)=q_{22}(0)=1,\qquad q_{12}(0)=q_{21}(0)=0,\qquad r_{11}(0)=r_{22}(0)=10^{-2},\qquad r_{12}(0)=r_{21}(0)=0 .$$

The source notes that the equations preserve these restrictions, so the two student units remain interchangeable at every time: they keep the same norm and the same overlaps with each teacher unit, and the state is described by four numbers rather than by the full matrices.

```quote
We also restrict the initial conditions to
$$Q_{1,1}=Q_{2,2},\quad R_{1,1}=R_{2,2},\quad R_{1,2}=R_{2,1}.$$ (53)
Because of the symmetry of the system, these restrictions are preserved throughout the learning. Specifically, we use
$$\mathbf{Q}=\begin{bmatrix}1&0\\0&1\end{bmatrix},\quad\mathbf{R}=\begin{bmatrix}10^{-2}&0\\0&10^{-2}\end{bmatrix}.$$
```

> [!notation]
> - $N$ — the dimension of the inputs. Here $N$ is an input dimension, not a width.
> - $K_1$ — the number of hidden units of the student. Here $K_1$ counts units, not a kernel.
> - $M$ — the number of hidden units of the teacher.
> - $q$ — the matrix of overlaps between two student units, $q_{ik}=w_i^\top w_k/N$.
> - $r$ — the matrix of overlaps between a student unit and a teacher unit, $r_{in}=w_i^\top w_n^\star/N$.

## Remarks

- The source writes the overlap matrices as `Q` and `R`; this note writes them $q$ and $r$, because $R$ is the risk in this wiki.
- These are the initial conditions of the integration that produces the measured plateau lengths of [[The plateau of a soft committee machine lengthens as its teacher units become more correlated]]. The separate simulation in the same section draws each initial student weight vector in a random direction instead, which is the condition of [[Random initial weight directions]], and checks the dynamics without measuring the plateau.

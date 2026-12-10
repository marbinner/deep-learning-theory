---
type: result
summary: A soft committee machine trained by one-pass SGD first sits on a long plateau in which every student unit overlaps every teacher unit equally, and then specialises, each unit aligning with one teacher unit as the error falls sharply.
rigor: empirical
provenance: published
source: "[[goldt2020dynamics]]"
locator: "Section 2"
models: ["[[Teacher-student setup]]"]
assumes: ["[[Isotropic Gaussian covariates]]", "[[Teacher-student regression on Gaussian inputs]]", "[[Soft committee machine (definition)]]", "[[Squared loss]]", "[[One-pass SGD]]", "[[Random initial weight directions]]", "[[Large input dimension with a finite number of hidden units]]"]
about: ["[[Online learning dynamics in teacher-student models]]"]
review: draft
---

Consider a [[soft committee machine (definition)|soft committee machine]] with $K_1\ge M$ hidden units and the erf activation $g(x)=\operatorname{erf}(x/\sqrt{2})$, trained on the labels of [[Teacher-student regression on Gaussian inputs]] by [[One-pass SGD]] on the [[Squared loss]], in the limit of large input dimension with a fixed width. Its generalisation error falls at first, then stays for a long stretch of training on a plateau on which every student unit has roughly the same [[Order parameters of a teacher-student model|overlap]] with every teacher unit, and then falls sharply as the units specialise: each student unit comes to overlap strongly with one teacher unit and little with the others.

```quote
One notable feature of $\epsilon_{g}(\alpha)$ in SCMs is the existence of a long
plateau with sub-optimal generalisation error during training. During this
period, all student nodes have roughly the same overlap with all the teacher
nodes, $R_{in}=\mathrm{const.}$ (left inset in Fig. 1b). As training continues,
the student nodes “specialise” and each of them becomes strongly correlated
with a single teacher node (right inset), leading to a sharp decrease in
$\epsilon_{g}$. This effect is well-known for both batch and online
learning 18 and will be key for our analysis.
```

> [!notation]
> - $N$ — the dimension of the inputs. Here $N$ is an input dimension, not a width.
> - $M$ — the number of hidden units of the teacher.
> - $K_1$ — the number of hidden units of the student. Here $K_1$ counts units, not a kernel.
> - $g$ — the activation function of the teacher and the student.
> - $\operatorname{erf}$ — the error function, the integral of the standard normal density.

## Method

The source shows the plateau in a single run of online SGD with $N=784$ inputs, $M=4$ teacher units, a learning rate $\eta=0.2$ and several student widths $K_1$, and in the numerical integration of the order-parameter equations for the same sizes (Figure 1b, Section 2). The two agree. The plateau and the specialisation are also described as well known for both batch and online learning.

## Remarks

- The plateau is a statement about the trajectory, not only about the end point: the final generalisation error of a soft committee machine is set by the fixed point that training reaches long after the plateau, as [[The generalisation error of a soft committee machine grows linearly with the number of superfluous hidden units]] gives it.
- Nothing here says that specialisation is necessary for a small final error: the source reports that ReLU students do not specialise and still reach an error that grows with the number of superfluous units, and that linear networks have no specialisation transition at all (Section 2).
- The source's symbol for the overlap of student unit $i$ with teacher unit $n$ is `R_{in}`, the symbol of this wiki is $r_{in}$; the two are the same matrix.

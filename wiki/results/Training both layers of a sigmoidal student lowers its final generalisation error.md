---
type: result
summary: A sigmoidal two-layer student trained on both layers by one-pass SGD has a final generalisation error that falls with its number of hidden units, where a soft committee machine's rises.
rigor: empirical
provenance: published
source: "[[goldt2020dynamics]]"
locator: "Section 3, Figure 3"
models: ["[[Teacher-student setup]]"]
assumes: ["[[Isotropic Gaussian covariates]]", "[[Teacher-student regression on Gaussian inputs]]", "[[Two-layer network (definition)]]", "[[Squared loss]]", "[[One-pass SGD]]", "[[Random initial weight directions]]", "[[Large input dimension with a finite number of hidden units]]", "[[Infinite training time]]"]
about: ["[[Online learning dynamics in teacher-student models]]"]
review: draft
---

Train a [[Two-layer network (definition)|two-layer network]] with the erf activation $g(x)=\operatorname{erf}(x/\sqrt{2})$ on both layers, with $K_1\ge M$ hidden units, on the labels of [[Teacher-student regression on Gaussian inputs]] by [[One-pass SGD]] on the [[Squared loss]], in the limit of large input dimension with a fixed width. Then, with all other parameters equal, increasing the number of hidden units $K_1$ lowers the [[Teacher-student generalisation error|generalisation error]] after training has converged for the widths of the source's runs, although for large students convergence to the denoising solution can fail, and a student that gets stuck on a plateau then has a higher error than the denoising solution (Section 3). This is the opposite of what the same activation gives when only the first layer is trained, where the final error rises with $K_1$ ([[The generalisation error of a soft committee machine grows linearly with the number of superfluous hidden units]]).

```quote
We plot the generalisation dynamics of students with increasing $K$ trained on
a teacher with $M=2$ in Fig. 3a. Our first observation is that increasing the
student size $K\geq M$ decreases the asymptotic generalisation error
$\epsilon_{g}^{*}$, with all other parameters being equal, in stark contrast to
the SCMs of the previous section.
```

> [!notation]
> - $N$ — the dimension of the inputs. Here $N$ is an input dimension, not a width.
> - $M$ — the number of hidden units of the teacher.
> - $K_1$ — the number of hidden units of the student. Here $K_1$ counts units, not a kernel.
> - $g$ — the activation function of the teacher and the student.
> - $\operatorname{erf}$ — the error function, the integral of the standard normal density.

## Method

The source trains students of increasing width on a teacher with $M=2$ and $N=500$ inputs, with learning rate $\eta=0.05$, output-noise standard deviation $\sigma_0=0.01$ and every teacher second-layer weight equal to $v^\star=4$, and reports the generalisation error after convergence for each width (Figure 3a, Section 3). The decrease with the width is an observation over these runs; the same source checks the order parameters at the end of a run with $K_1=5$.

## Remarks

- The source reads the mechanism off the final order parameters: several student units specialise to the same teacher unit and their second-layer weights sum to the teacher's, so the student averages several estimates of one teacher unit. It calls this the denoising solution and finds it in sigmoidal networks (Section 3).
- For $M=1$ a perturbative solution of the order-parameter equations from an ansatz for that solution gives $\varepsilon^\star=\eta(\sigma_0 v^\star)^2/(2\sqrt{3}K_1\pi)+O(\eta\sigma_0^2)$, a decay like $1/K_1$ (Eq. (15)). This is a calculation, not a measurement, and the note states the observed decrease as the finding.
- The source reports that the same experiment on linear and ReLU students gives a final error that stays constant with $K_1$ rather than falling, and that a fixed point with lower error exists but is not reached from small random initial weights in those cases (Section 3, Figure 4).
- The source writes the width as `K` and the final error as `\epsilon^*_g`; this note writes them $K_1$ and $\varepsilon^\star$.

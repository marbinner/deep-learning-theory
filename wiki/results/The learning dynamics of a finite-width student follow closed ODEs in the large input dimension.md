---
type: result
summary: The expected learning dynamics of a finite-width two-layer student trained by online SGD on teacher data is captured by closed ODEs in the large input dimension, and the final generalisation error is computed from them.
rigor: proved
kind: theorem
provenance: published
source: "[[goldt2020dynamics]]"
locator: "Theorem 1.1"
models: ["[[Two-layer network]]"]
assumes: ["[[Teacher-student regression on Gaussian inputs]]"]
about: ["[[Feature learning in deep non-linear networks]]"]
review: draft
---

Let the inputs be i.i.d. standard normal and the labels come from a fixed two-layer teacher with $M$ hidden units, activation $g$ and additive Gaussian noise, as in [[Teacher-student regression on Gaussian inputs]]. Train a two-layer student by one-pass (online) SGD. Define the macroscopic state $\nu^\mu$ that collects the overlaps of the student weights with the teacher weights, and the scaled time $\alpha = \mu / N$ where $\mu$ counts the examples seen. Then, under assumptions (A1)–(A4), the expected distance between the macroscopic state and the solution of a closed system of ordinary differential equations in the scaled time — with the macroscopic state as its unknown and a right-hand side that depends only on it, and initial condition the initial macroscopic state — is at most $C_1/\sqrt{N}$ uniformly over $0 \le \mu \le N T_1$, where $C_1$ is a constant depending on the horizon but not on $N$: the ODE solution tracks the stochastic state in expectation, not the state itself. The final generalisation error is read off from the solution of these ODEs.

```quote
Choose $T\!>\!0$ and define $\alpha\equiv\mu/N$. Under assumptions (A1) – (A4), and for any $\alpha>0$, the macroscopic state $m^{\mu}$ satisfies [...] where $C(T)$ is a constant depending on $T$, but not on $N$, and $m(\alpha)$ is the unique solution of the ODE $$\frac{\operatorname{d}\!}{\operatorname{d}\!t}m(\alpha)=f(m(\alpha))$$ with initial condition $m^{*}$.
```

> [!notation]
> - $M$ — the number of hidden units of the teacher.
> - $g$ — the activation function of the teacher and the student.
> - $N$ — the dimension of the inputs. Here $N$ is an input dimension, not a width.
> - $\nu$ — the macroscopic state, the overlaps of the student with the teacher; $\nu^\mu$ is its value at example $\mu$ and $\nu(\alpha)$ its solution at scaled time $\alpha$.
> - $\alpha$ — the scaled time $\mu / N$.
> - $\mu$ — the index of a training example.
> - $C_1$ — a constant depending on the training horizon but not on the dimension $N$.
> - $T_1$ — the training horizon, the number of examples seen; the source writes it as `T`.

## Proof

The theorem is Theorem 1.1 of the source; the proof is an adaptation of the Konishi-type concentration argument for stochastic approximation, controlling the difference between the stochastic dynamics of the overlaps and the deterministic ODE over the whole training run.

## Remarks

- The result is exact in the large input dimension with finite widths: it replaces the high-dimensional SGD dynamics, in expectation and to within $C_1/\sqrt{N}$, by a closed low-dimensional system, which is what makes the final generalisation error computable.
- The statement holds under the paper's assumptions (A1)–(A4), which fix the data, the activation, the deterministic bounded initial macroscopic state and the finite constants; the two layers may have different learning rates and the initial weights are drawn from a stated distribution, so the initialization, objective, algorithm and regime are all restricted by the setup.
- The paper uses these ODEs to show that the final generalisation error increases with the size of the student network when the teacher is smaller, a form of double descent in the teacher-student setting.
- The source writes the macroscopic state as `m`, the scaled time as `α`, the ODE right-hand side as `f`, the horizon as `T` and the initial condition as `m^*`, a symbol the paper does not define but that assumption (A3) identifies as the deterministic initial macroscopic state. This note keeps `α` and `μ`, renames the macroscopic state to $\nu$ and the horizon to $T_1$, and describes the right-hand side and the initial condition in prose, because the wiki reserves $m$ (as the width), $f$ and the horizon letter.
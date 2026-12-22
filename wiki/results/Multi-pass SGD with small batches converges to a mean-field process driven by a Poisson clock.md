---
type: result
summary: "For multi-index models trained by SGD on small batches of one sample proportional to the dimension, the weights and training projections follow a mean-field process with memory and Poisson jumps over a fixed number of epochs."
rigor: proved
kind: theorem
provenance: published
source: "[[fan2026highdimensional]]"
locator: "Theorems 2.6 and 2.7; Remark 2.8"
assumes: ["[[Small random batches of one sample with a learning rate proportional to the batch size]]", "[[Independent design entries with all moments bounded]]", "[[Proportional growth of the sample and the input dimension]]", "[[A fixed number of epochs as the dimension grows]]", "[[Loss gradient of linear growth with two bounded derivatives]]", "[[Coordinates of the start and of the teacher with a joint limiting law]]", "[[Fixed finite width]]"]
uses: ["[[Multi-index model (definition)]]", "[[Stochastic modified equation]]"]
frameworks: ["[[Dynamical mean-field theory]]", "[[High-dimensional asymptotics]]"]
models: ["[[Multi-index models]]"]
about: ["[[Effective dynamics of summary statistics]]", "[[Data reuse in multi-index learning]]"]
quantity: ["[[Order parameters of a teacher-student model]]"]
review: draft
---

Fit a multi-index model with a fixed number of weight vectors by SGD on a regularized training objective. Every batch is a uniform draw from the same $n$ examples, with $n/d \to \omega$. Count time in epochs and take $\omega$ and the time horizon $T$ fixed. The inputs are divided by $\sqrt d$ and the weights are of order one in each coordinate.

Then for all times $t_1 \le \dots \le t_j \le T$, almost surely as $n, d \to \infty$:

- the empirical distribution over the $d$ coordinates of the weights at these times, together with the teacher weights, converges to the law of a process $\vartheta_t$ at these times;
- the empirical distribution over the $n$ examples of the training projections $x_i^\top\theta$ at these times, together with the teacher projections and the label noise, converges to the law of a process $\chi_t$ at these times.

The two processes solve a closed system that has exactly one solution. The process $\vartheta_t$ has a drift that depends on its own past and a Gaussian noise with correlations in time. The process $\chi_t$ is a Gaussian process plus a jump at every event of a Poisson process of rate $\bar B$, the limit of the batch size on its scale. The jumps are the moments at which the example is drawn.

If the noise of the batches is replaced by Gaussian noise of the same covariance, as in the [[Stochastic modified equation|stochastic modified equation]] of the algorithm, the same statement holds with a Brownian motion in place of the Poisson process.

```quote
showing that on fixed time horizons $[0,T]$, finite-time marginals of the empirical distributions of coordinates of $(\{\bm{\theta}^{t}\}_{t\in[0,T]},\bm{\theta}^{*})$ and $(\{\mathbf{X}\bm{\theta}^{t}\}_{t\in[0,T]},\mathbf{X}\bm{\theta}^{*},\bm{\varepsilon})$ for both the SGD process (7) and SME process (8) converge in law to the preceding DMFT processes
```

> [!notation]
> - $\vartheta_t$ — the limit process of the weights at one input coordinate, at time $t$ in epochs.
> - $\chi_t$ — the limit process of the projection of one training input on the weights, at time $t$ in epochs.

## Proof

Appendices A to C of the source. Existence and uniqueness follow from a fixed-point argument for the correlation and response functions. For the convergence, the source discretizes time, writes the discrete dynamics as an approximate message passing iteration, whose limit is known, and shows that the error of the discretization vanishes uniformly in the dimension.

## Remarks

- **How long it covers.** A fixed number of epochs, that is of order $n/B$ steps for batches of $B$ examples. With $B = 1$ this is $O(d)$ steps, as in the online limits, but on repeated examples. The limit of long time is left open (Section 4).
- **What is new against fresh examples.** The overlaps alone do not close: the limit is a process with memory and not a system of ordinary differential equations. When $\omega \to \infty$ at a fixed number of steps per dimension, the memory disappears and the limit is that of online SGD. The source shows this for batches of one example and a penalty that is scaled along with the time (Section 3.2).
- **Batch size.** The limit depends on the learning rate and on $\bar B$, and not on the exponent of the batch size (Remark 2.8). For learning rates that go to zero after the dimension has gone to infinity, the limit is that of gradient flow (Section 3.1).
- The training error is a function of the two processes and converges with them. So does the test error, for Gaussian inputs (Remark 2.9).
- **In simulations.** On two non-convex problems with a Huber loss, $n = 8000$, $d = 10000$ and a large learning rate, SGD and its Gaussian approximation differ markedly over four epochs, as the equations predict. Gradient flow from the last iterates then brings the norm and the overlap back together for one activation and not for the other (Section 3.4, Figures 2 and 3).
- The source writes the ratio $n/d$ as `γ`, the batch size as `κ` and the learning rate on its scale as `η̄`.

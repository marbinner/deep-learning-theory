---
type: definition
kind: procedure
family: optimizer
aliases: [Schedule-free learning]
summary: "A training procedure that replaces the learning-rate schedule by an average of the iterates, with gradients evaluated at a point interpolated between the base sequence and that average."
axis: algorithm
source: "[[defazio2024road]]"
locator: "Section 2, Equations 3-5, and Algorithm 1"
order: first
adaptive: yes
momentum:
decoupled-weight-decay: yes
state-per-parameter: 2
update-geometry: preconditioned
review: draft
---

**Schedule-free optimization** is a training procedure that replaces the learning-rate schedule by an average of the iterates. It keeps a base sequence $z_t$, on which the step of a base optimizer is taken, and returns an evaluation sequence $\theta_t$ that is a running average of the base sequence; each stochastic gradient is evaluated at a point $a_t$ that interpolates between the two. With $g_t$ the stochastic gradient at $a_t$, $\eta_t$ the learning rate at step $t$, $\beta \in [0, 1]$ the momentum parameter and $c_t = 1/t$, it starts from $z_1 = \theta_1$ and iterates

$$a_t = (1 - \beta) \, z_t + \beta \, \theta_t, \qquad z_{t+1} = z_t - \eta_t \, u_t, \qquad \theta_{t+1} = (1 - c_{t+1}) \, \theta_t + c_{t+1} \, z_{t+1},$$

where $u_t$ is the step of the base optimizer at $a_t$. For [[Stochastic gradient descent (definition)|stochastic gradient descent]] $u_t = g_t$; for [[AdamW]] it is the preconditioned gradient with the weight decay applied at $a_t$ rather than added to the gradient,

$$u_t = \frac{g_t}{\sqrt{\nu_t} + \xi} + \lambda \, a_t, \qquad \nu_t = \beta_2 \, \nu_{t-1} + (1 - \beta_2) \, g_t^2,$$

where $\nu_t$ is the running average of the entrywise square of the gradient, $\beta_2$ its decay rate, $\xi$ a small constant that keeps the denominator away from zero and $\lambda$ the strength of the weight decay, and the square, the square root and the division act on each coordinate.

> [!notation]
> - $z_t$ — the base sequence: the parameters on which the base optimizer's step is taken.
> - $a_t$ — the gradient-location sequence: the point at which the stochastic gradient of step $t$ is evaluated.
> - $\beta$ — the momentum parameter, in $[0, 1]$: the weight of the evaluation sequence in the gradient location.
> - $c_t$ — the weight of the base sequence at step $t$ in the running average that is returned.
> - $u_t$ — the step that the base optimizer takes at the gradient location.

```quote
We propose the following method, which we call Schedule-Free SGD:

$\displaystyle y_{t}$
$\displaystyle=(1-\beta)z_{t}+\beta x_{t},$
(3)

$\displaystyle z_{t+1}$
$\displaystyle=z_{t}-\gamma\nabla f(y_{t},\zeta_{t}),$
(4)

$\displaystyle x_{t+1}$
$\displaystyle=\left(1-c_{t+1}\right)x_{t}+c_{t+1}z_{t+1},$
(5)

where $c_{t+1}=1/(t+1)$ and $z_{1}=x_{1}$ is the initial point. Note that with this weighting, the $x$ sequence is just an online equal-weighted average of the $z$ sequence. The $y$ sequence is the gradient location sequence (on which gradients are evaluated at each step) and the $x$ sequence is the evaluation sequence, our current best estimate of the parameters. The $z$ sequence is the base sequence, which is where the base optimizer's update is performed (in this case SGD).
```

## Remarks

- The source writes the evaluation sequence as `x`, the gradient-location sequence as `y`, the base sequence as `z` and the learning rate as `γ`; here they are $\theta$, $a$, $z$ and $\eta$, because $x$ and $y$ are the wiki's input and label.
- The properties of this entry are those of Schedule-Free AdamW, Algorithm 1 of the source, which is the form the paper reports for its language, recommendation, MRI and fine-tuning problems and the core algorithm of the entry that won the AlgoPerf self-tuning track. It keeps two tensors of the size of the parameters, the base sequence $z_t$ and the second moment $\nu_t$; the gradient location is computed from the latest values of the base and evaluation sequences and is never stored. Schedule-Free SGD is the same construction with $u_t = g_t$: it keeps one such tensor, $z_t$, and takes the same step size in every coordinate.
- The momentum is not one of the classical forms: the paper calls it an alternative form of momentum that replaces traditional momentum. At $\beta = 1$ the gradient location is the average itself (Equation 3), which is primal averaging, and Theorem 4 shows that with equal weights the update at $\beta = 1$ is Polyak momentum with a time-varying factor; at $\beta = 0$ the gradient location is the base sequence, which is Polyak–Ruppert averaging.
- Algorithm 1 folds the bias correction of the second moment and a linear warmup into the learning rate and weights the average by the square of the learning rate, $c_{t+1} = \eta_t^2 / \sum_{i=1}^{t} \eta_i^2$, instead of weighting it equally; the source reports that a warmup over a fixed number of steps is still needed.
- The weight decay can be computed at either the gradient location or the base sequence; the paper uses the gradient location, which it reports as significantly better on ImageNet and NanoGPT, and reads the decay there as the usual penalty on the loss at the point where the gradient is taken.
- The source's reason that the average can stand in for a schedule is that the evaluation sequence is an average of the base sequence, and so behaves as a linear-decay schedule that ends at the current step rather than at a fixed horizon (Section 2.3).

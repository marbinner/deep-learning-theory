---
type: result
summary: "An affine invariant set attracts the diffusion model of SGD if, in every normal direction, the curvature of the loss plus that of the noise along this direction exceeds half the curvature of the total normal noise."
rigor: proved
kind: theorem
provenance: published
source: "[[chen2023stochastic]]"
locator: "Theorem 4.2, proof in Appendix E.1"
assumes: ["[[SGD modelled by a diffusion with the mean and covariance of its steps]]", "[[Smooth loss and gradient noise around an affine set of weights]]"]
independent-of: [data, target, architecture, regime]
shows: ["[[Stochastically attractive invariant set]]"]
uses: ["[[Gradient noise covariance]]"]
about: ["[[Stochastic collapse]]", "[[SGD noise]]"]
review: draft
---

Let the weights $\theta_t\in\mathbb{R}^p$ follow the [[SGD modelled by a diffusion with the mean and covariance of its steps|diffusion model of stochastic gradient descent]] with diffusion matrix $D(\theta)=\frac{\eta}{2B}C(\theta)$, within some distance of an affine set $\mathcal{S}$ of any dimension. Let $\mathcal{S}$ be preserved by this process, and let the [[Smooth loss and gradient noise around an affine set of weights|loss and the noise be smooth around it]]. Let $P$ be the orthogonal projection onto the directions normal to $\mathcal{S}$, and write $\partial_{\nu}^{2}$ for the second derivative in the direction of a unit vector $\nu$.

Suppose there is a $\delta>0$ such that at every $\theta\in\mathcal{S}$ and for every unit vector $\nu$ normal to $\mathcal{S}$

$$\partial_{\nu}^{2}\bigl(\nu^\top D\,\nu\bigr)>\delta $$

and

$$\partial_{\nu}^{2}\Bigl(\mathcal{L}-\tfrac12\operatorname{tr}(PDP)+(1-\delta)\,\nu^\top D\,\nu\Bigr)>0 .$$

Then $\mathcal{S}$ is [[Stochastically attractive invariant set|stochastically attractive]].

```quote
If there exists $\delta>0$ such that $\nabla^{2}_{\hat{n}}\hat{n}^{\intercal}D\hat{n}^{\intercal}>\delta$ and [...] for any unit normal vector $\hat{n}\in\mathbb{R}^{d}$ perpendicular to $A$ and $\theta\in A$, then $A$ is stochastically attractive.
```

> [!notation]
> - $\mathcal{S}$ — the affine set of weights.
> - $D(\theta)$ — the diffusion matrix: half the covariance of the noise per unit of time.
> - $P$ — the orthogonal projection onto the directions normal to $\mathcal{S}$.
> - $\nu$ — a unit vector normal to $\mathcal{S}$; $\partial_{\nu}^{2}$ is the second derivative in this direction.
> - $\delta$ — a positive margin.
> - $\zeta$ — in the remarks, the size of the label noise.

## Proof

Appendix E.1. The source shows that a small power of the distance from $\mathcal{S}$ is a supermartingale close to $\mathcal{S}$: its expected change is negative exactly because of the second condition. A maximal inequality then bounds the probability that the distance ever reaches a given value. The formal version (Theorem E.1) states that $\mathcal{S}$ is invariant, which the version in the main text leaves out. For the process printed there, the drift enters its condition with the wrong sign. The proof and the version in the main text have the sign used here.

## Remarks

- **Sufficient, not necessary.** If the condition fails, the theorem says nothing. The source explains why: the condition can hold in some normal directions and fail in others.
- **Reading the condition.** Near $\mathcal{S}$ the noise in the normal directions has two effects on the distance. The part of the noise that points along the line to $\mathcal{S}$ lowers the logarithm of the distance on average, as for one parameter. The parts at right angles to that line raise it. The three terms are the pull of the loss, the total normal noise that pushes out, and the radial noise that pulls in. This reading, and the next two remarks, are of this note.
- **One normal direction.** If $\mathcal{S}$ has dimension $p-1$, then $\operatorname{tr}(PDP)=\nu^\top D\,\nu$. For small $\delta$ the condition becomes $\partial_{\nu}^{2}\mathcal{L}+\frac12\partial_{\nu}^{2}(\nu^\top D\,\nu)>0$, the condition of [[Gradient noise makes an invariant point attractive when half its curvature outweighs the negative curvature of the loss]].
- **Many normal directions.** Noise helps only where the radial part is more than half of the total normal noise. If the normal noise has the same variance, proportional to the squared distance from the set, in each of $k$ normal directions, then for $k\ge2$ the noise does not help to meet the condition. So more noise does not always mean more attraction.
- **It does not cover a whole dead neuron.** For the set of [[Dead and duplicated neurons stay so under every minibatch step|a dead neuron]], take for $\nu$ a direction in which only the incoming weights change. Along this line the outgoing weights are zero, so the loss of every example is constant and $\nu^\top D\,\nu=0$. The first condition then fails, for any data. For two equal neurons the same happens in the direction in which only their outgoing weights move apart. The set can attract all the same. The source shows it for one neuron with one input and one output, in the diffusion model of training with label noise and the squared loss (Theorem 5.1): if the activation $\varphi$ is smooth with $\varphi(0)=0$, the dead neuron attracts if
$$\frac{\eta\zeta^2\lvert\varphi'(0)\rvert}{2}>\frac{\lvert\sum_ix_iy_i\rvert}{\sum_ix_i^2},$$
  where $\zeta$ is the size of the label noise. The proof treats two lines through the dead neuron as preserved by the process. That is exact only for a linear activation, and the source does not discuss the error, which is of higher order near the set. These remarks on the condition and on the proof are of this note.
- **Too much noise.** In a simulation with two neurons, attraction to the set of equal neurons grows with the learning rate and with the label noise up to a point, and stops beyond it (Appendix G, Figure 7).
- **A model of SGD, for all time.** The process is a stochastic differential equation, as in the theorem for one parameter. The source proves nothing for discrete steps, and it evaluates the condition for no network larger than one scalar neuron.

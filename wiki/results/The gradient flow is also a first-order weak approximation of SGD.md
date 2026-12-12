---
type: result
summary: Any stochastic differential equation with drift minus the gradient of the loss and a diffusion coefficient in the class G is a first-order weak approximation of SGD, and in particular the deterministic gradient flow is one.
rigor: heuristic
provenance: published
source: "[[li2017stochastic]]"
locator: "Remark 4"
assumes: ["[[Lipschitz gradient of the training objective]]", "[[Small constant learning rate]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
about: ["[[Stochastic differential equation approximations of SGD]]", "[[Stochastic differential equations for SGD]]"]
review: draft
---

Let $\mathcal{L}$ and each per-example loss $\ell_i$ satisfy the conditions of [[The stochastic modified equation is a weak approximation of SGD]]: [[Lipschitz gradient of the training objective|Lipschitz gradients]], derivatives up to order seven of polynomial growth, gradients that grow at most linearly, and a test function $h$ in the class $G$ whose derivatives up to order six are of polynomial growth. The source observes, in a remark after its approximation theorem, that if the drift of a stochastic differential equation is taken to be $b=-\nabla_\theta\mathcal{L}$ and its diffusion coefficient $\sigma$ is any function in $G$ — with its sufficiently high derivatives also in $G$ — then the moments of one step of the equation and of one step of the iteration match up to order $\eta^2$, and the equation is a first-order [[order of weak approximation|weak approximation]] of the SGD iterates: for every test function $h\in G$ there is a constant $c$ independent of $\eta$ such that for every $k=0,1,\dots,\lfloor T/\eta\rfloor$,

$$\bigl|\mathbb{E}\,h(\hat\theta_{k\eta})-\mathbb{E}\,h(\theta_k)\bigr|\le c\eta,$$

where $\hat\theta_t$ solves the equation. In particular, the source states, the [[gradient flow]] of $\mathcal{L}$ — the equation with drift $-\nabla_\theta\mathcal{L}$ and no noise — is a first-order weak approximation of the SGD. The remark asserts this conclusion without a separate verification for $\sigma\equiv 0$; whether the one-step moment condition holds for that choice the paper does not say.

The order-one [[stochastic modified equation]], with drift $-\nabla_\theta\mathcal{L}$ and diffusion coefficient $(\eta C)^{1/2}$, is a first-order weak approximation too. Its weak error constant is lower than the gradient flow's, while the order of convergence as $\eta\to 0$ is the same; the source states that the lower constant can be shown empirically, and leaves the analytic estimate of it to the Itô–Taylor expansion, beyond the scope of the paper.

```quote
From above, we also observe that if we pick $b(x)=-\nabla f(x)$ and $\sigma(x)$ to be any function in $G$ (and its sufficiently high derivatives are also in $G$), then we have matching moments up to order $\eta^{2}$ and hence we can conclude that for this choice, the resulting SDE is a first order weak approximation of the SGD, with $|\mathbb{E}g(X_{k\eta})-\mathbb{E}g(x_{k})|\leq C\eta$, $k=0,1,\dots,N$. In particular, the deterministic gradient flow is a first order weak approximation of the SGD.
```

> [!notation]
> - $\hat\theta_t$ — the process that solves the stochastic differential equation of the statement: the gradient flow when its diffusion coefficient is zero, the order-one stochastic modified equation when it is $(\eta C)^{1/2}$.

## Proof

The source states the observation in Remark 4 of Appendix C, right after Theorem 1, without a proof of its own: the moments of one step of the equation with drift $b=-\nabla f$ and any diffusion coefficient in $G$ match those of one SGD step up to order $\eta^2$, which is the one-step condition that the proof of Theorem 1 checks for the stochastic modified equation before Milstein's Theorem 2 turns it into the global error of order $\eta$. The remark then draws the gradient-flow conclusion with "in particular", without a separate verification for $\sigma\equiv 0$: whether the one-step moment condition holds for that choice the paper does not say.

## Remarks

- The source writes the process as `X_t`, the objective as `f`, the drift as `b`, the diffusion coefficient as `$\sigma$` and the test function as `g`; they are $\hat\theta_t$, $\mathcal{L}$, $b$, $\sigma$ and $h$ here.
- The gradient flow is the equation with $\sigma\equiv 0$. The remark's "in particular" extends the observation to it without a separate verification, and whether the one-step moment condition holds for that choice the paper does not say.
- The remark says what the noise term buys: not a better order of convergence but a lower error constant — the source states that with the choice $\sigma=\Sigma^{1/2}$, the [[gradient noise covariance]] of the iteration, the weak error is lower, though it does not report an experiment comparing the two, and the order of convergence is the same. It leaves the analytic estimate of the constant to the Itô–Taylor expansion, beyond the scope of the paper.
- The claim is about the weak error over a fixed time interval, under the same regularity conditions as [[The stochastic modified equation is a weak approximation of SGD]]; it does not say the two processes stay close at any one time, and it does not extend to times that grow as the learning rate falls.
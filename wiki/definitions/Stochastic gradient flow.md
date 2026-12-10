---
type: definition
kind: procedure
summary: Stochastic gradient descent in continuous time in which each example is active for a random interval, so that a fixed fraction of the examples drives the gradient at every instant.
axis: algorithm
source: "[[mignacco2020dynamical]]"
locator: "Section 3, Eqs. (9) and (10)"
review: draft
---

In **stochastic gradient flow** the weights follow the continuous-time equation

$$\frac{\mathrm{d}w_t}{\mathrm{d}t}=-\lambda w_t-\sum_{i=1}^{n}s_i(t)\,y_i\,\ell'\Bigl(y_i\,\varphi\Bigl(\frac{w_t^\top x_i}{\sqrt{d}}\Bigr)\Bigr)\,\varphi'\Bigl(\frac{w_t^\top x_i}{\sqrt{d}}\Bigr)\,\frac{x_i}{\sqrt{d}},$$

where $\ell'$ is the derivative of the loss with respect to its argument and $\varphi'$ the derivative of the activation, so that the product is the derivative of the loss of the margin $\ell\bigl(y_i\varphi(\cdot)\bigr)$. The example $i$ is active at time $t$ when $s_i(t)=1$: an inactive example switches on at rate $1/\tau$ and an active one switches off at rate $(1-\beta)/(\beta\tau)$, so that a fraction $\beta$ of the examples is active on average and each stays active for a time of order $\tau\beta/(1-\beta)$. With $\beta=1$ every example is always active and the flow is gradient flow.

> [!notation]
> - $s_i(t)$ — the activity of example $i$ at time $t$: one when it drives the gradient, zero otherwise.
> - $\tau$ — the persistence time of an example: the rate at which an inactive example becomes active is $1/\tau$.
> - $\beta$ — the fraction of the examples that is active on average.

```quote
Persistent SGD is defined by a stochastic process for $s_{\mu}(t)$ given by the following probability rules

$$\begin{split}&{\rm Prob}(s_{\mu}(t+\eta)=1|s_{\mu}(t)=0)=\frac{1}{\tau}\eta\\
&{\rm Prob}(s_{\mu}(t+\eta)=0|s_{\mu}(t)=1)=\frac{(1-b)}{b\tau}\eta,\end{split}$$

(9)

where $s_{\mu}(0)$ is drawn from the probability distribution (8). In this case, for each time slice one has on average $B=bn$ patterns that are active and enter in the computation of the gradient. The main difference with respect to the usual SGD is that one keeps the same patterns and the same minibatch for a characteristic time $\tau b/(1-b)$. Again, setting $b=1$ one gets full-batch gradient descent and all the patterns are always active.

#### Stochastic gradient flow —

To write the DMFT we consider
a continuous-time dynamics defined by the $\eta\rightarrow 0$ limit.
This limit is not well defined for the usual SGD dynamics
described by the rule (8) and we consider instead its persistent version described by Eq. (9). In this case the stochastic process for $s_{\mu}(t)$ is well defined for $\eta\rightarrow 0$ and one can write a continuous-time equation as

$$\dot{\rm w}_{j}(t)=-\lambda{\rm w}_{j}(t)-\sum_{\mu=1}^{n}\,s_{\mu}(t)\Lambda^{\prime}\left(y_{\mu},\frac{{\bf w}(t)^{\top}{\bf x}_{\mu}}{\sqrt{d}}\right)\frac{{\rm x}_{\mu,j}}{\sqrt{d}},$$

(10)

Again, for $b=1$ one recovers the gradient flow. We call Eq. (10) stochastic gradient flow (SGF).

## 4 Dynamical mean-field theory for SGF
```

## Remarks

- The source calls this stochastic gradient flow, and defines it as the continuous-time limit of the persistent version of SGD; the ordinary SGD of sampling with replacement has no limit as the step size vanishes (Section 3).
- The flow is a gradient flow on the objective of [[Logistic loss|the loss]] plus the ridge penalty, with the sum over the examples replaced by a random subset.
- The source writes the learning rate as `\eta`, the batch size as `B = b n`, and the derivative of its loss function as `\Lambda'`; this note uses the wiki's symbols and writes the derivative of the loss out.

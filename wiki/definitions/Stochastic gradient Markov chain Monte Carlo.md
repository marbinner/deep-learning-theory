---
type: definition
kind: procedure
axis: algorithm
aliases: [SG-MCMC, Stochastic gradient MCMC]
summary: A Markov chain Monte Carlo method that replaces the gradient of the posterior energy by a minibatch estimate, as in stochastic gradient Langevin dynamics or stochastic gradient Hamiltonian Monte Carlo.
source: "[[wenzel2020how]]"
locator: "Section 3.2"
uses: ["[[Stochastic gradient Langevin dynamics]]", "[[Tempered posterior]]"]
review: draft
---

**Stochastic gradient Markov chain Monte Carlo** (SG-MCMC) is a family of Markov chain Monte Carlo procedures that simulate a continuous-time dynamics whose stationary distribution is a [[Tempered posterior|tempered posterior]], and that replace the gradient of the posterior energy with an unbiased estimate computed on a minibatch of the training sample. [[Stochastic gradient Langevin dynamics]] and stochastic gradient Hamiltonian Monte Carlo are members of the family. Because the step size is finite and the minibatch gradient carries noise, the chain in general samples a perturbed distribution unless a Metropolis–Hastings correction is added.

```quote
Bayesian inference now corresponds to simulating the above SDE (5–6) and this requires numerical discretization.
For efficiency stochastic gradient Markov chain Monte Carlo (SG-MCMC) methods further approximate $\nabla_{{\bm{\theta}}}U({\bm{\theta}})$ with a minibatch gradient (Welling & Teh, 2011; Chen et al., 2014).
For a minibatch $B\subset\{1,2,\dots,n\}$ we
first compute the minibatch average gradient $\tilde{G}({\bm{\theta}})$,

$$\nabla_{{\bm{\theta}}}\tilde{G}({\bm{\theta}}):=-\frac{1}{|B|}\sum_{i\in B}\nabla_{{\bm{\theta}}}\log p(y_{i}|x_{i},{\bm{\theta}})-\frac{1}{n}\nabla_{{\bm{\theta}}}\log p({\bm{\theta}}),$$

(7)

and approximate $\nabla_{{\bm{\theta}}}U({\bm{\theta}})$ with the unbiased estimate $\nabla_{{\bm{\theta}}}\tilde{U}({\bm{\theta}})=n\nabla_{{\bm{\theta}}}\tilde{G}({\bm{\theta}})$.
```

## Remarks

- The source combines the scheme with layerwise preconditioning and a cyclical step-size schedule in its experiments (Section 3.3).
- [[izmailov2021what]] note that, with a non-vanishing step size and minibatch noise, SG-MCMC samples a perturbed version of the posterior and can be overdispersed; they use full-batch [[Hamiltonian Monte Carlo]] instead.

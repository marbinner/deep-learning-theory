---
type: result
summary: Below a threshold radius the sphere of the inner maximization of a wide two-layer network at random initialization holds one local optimum with high probability, which the source reads as the global one reached by its ascent.
rigor: heuristic
provenance: published
source: "[[deng2020understanding]]"
locator: "Theorem 5.1"
assumes: ["[[The first layer is Gaussian and the second layer random signs, at a fixed random draw]]", "[[Width above a power of the input dimension]]", "[[A small perturbation radius]]", "[[Small constant learning rate]]", "[[The residual between the label and the output stays between two positive constants]]", "[[The start of the ascent is uniform in the ball]]", "[[Squared loss]]"]
independent-of: [data]
supports: ["[[No first-order adversary beats projected gradient descent]]"]
uses: ["[[Projected gradient descent adversary]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Adversarial examples]]"]
review: draft
---

Under the settings of [[deng2020understanding]]'s Theorem 3.1 — a [[Two-layer network (definition)|two-layer network]] with softplus activations of width $m = \Omega(d^{5/2})$ whose weights are drawn at random as in [[The first layer is Gaussian and the second layer random signs, at a fixed random draw]], the residual of [[The residual between the label and the output stays between two positive constants]], the squared-error loss $(y - f(x + \delta))^2$ of equation (2) of the source, and the $\ell_2$ ball of radius $\varepsilon$ around the input — there is a threshold $\tau_\varepsilon > 0$ such that for $\varepsilon < \tau_\varepsilon$ the sphere of radius $\varepsilon$ carries only one local optimum of the loss with high probability: the source states the theorem for the minimisation form of the loss it proves on, the negative of the squared error, so its "local minimum" is this note's "local maximum". The source states the theorem informally, does not compute the threshold, and gives a proof sketch in Appendix A.6 that rests on Lemma 4.4 and its threshold $\Theta((\log m)^{-1})$, not on the $(\log m)^{-2}$ of Theorem 3.1; the note's `rigor` is `heuristic` for that reason. Its Theorem 3.1 shows that under the same settings the ascent from a start drawn uniformly in the ball reaches a local maximum of the loss in polynomially many steps, and the source reads the two together: below the threshold the single local optimum on the sphere is the global one, and projected gradient descent reaches it with high probability. The reading of the two theorems as a statement about the inner problem as a whole — that below the threshold there is one maximum for any adversary to find — is this note's, not the source's: the source compares projected gradient descent with no other adversary.

> [!notation]
> - $\tau_\varepsilon$ — the threshold radius of Theorem 5.1: below it the sphere carries one local optimum with high probability; the source does not compute it and states the theorem informally.
> - $\delta$ — the perturbation added to the input $x$ to make the adversarial example.
> - $\varepsilon$ — the radius of the perturbation set $\mathcal{S}$: the maximum change allowed to the input.

```quote
Under the settings of Theorem 3.1, there exists a threshold $\tau_{\varepsilon}>0$, such that for $\varepsilon<\tau_{\varepsilon}$, there is only one local minimum on the sphere with high probability.
```

## Remarks

- **What it says about the conjecture.** The conjecture is that no first-order adversary finds significantly better local maxima of the loss than projected gradient descent. This result is evidence for the conjecture in the regime it covers, and the relation is this note's reading: below the threshold radius the inner problem has one local maximum with high probability, so whichever adversary ascends the loss on that sphere, it can only stop at that maximum and none finds a better one. The source states neither the conjecture nor any comparison between adversaries: its Theorem 5.1 is about the landscape, and its Theorem 3.1 shows only that its own projected gradient ascent, from a start drawn uniformly in the ball, converges to a local maximum. The single maximum is what lets this note carry the step from that theorem to the conjecture, and without it the result would bear on the conjecture only through the tractability of the inner problem.
- **Where it holds.** The setting is far from the one of the conjecture: a two-layer fully connected network with softplus activations, the squared-error loss of equation (2) of the source, an $\ell_2$ ball, a radius below a threshold that the source does not compute, weights studied at their random initialization (Remark 1 of the source), and a scalar label from an unknown joint distribution. The source states the analysis for losses whose derivative with respect to the output of the network is bounded between two positive constants and whose second derivative is bounded, and says that under those two conditions all of its conclusions stand without changing the scale of $\varepsilon$ and $\eta$; it names the cross-entropy loss as an example and leaves the details to the reader (Section 5.2). The source's experiments are on a binary MNIST task on a multi-layer CNN and on simulated two-dimensional data on a two-layer network, and in its Conclusions it says the landscape becomes very complicated in the later phase of training, where using a first-order method is possible to result in a cyclic dynamic — outside the setting of Theorem 5.1.
- **What the threshold is not.** The threshold is a radius on the perturbation, not on the input scale: Section 5.1.1 reads the concentration as holding at the scale of $\varepsilon$, and the source's figures show the landscape with one local optimum at a small input scale. The threshold of Theorem 5.1 is not stated to depend on the input scale alone, and the proof of Appendix A.6 rests on Lemma 4.4, whose own threshold is $\Theta((\log m)^{-1})$; the threshold is not computed and the theorem is stated informally.
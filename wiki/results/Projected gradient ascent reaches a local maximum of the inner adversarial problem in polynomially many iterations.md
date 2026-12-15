---
type: result
summary: In a wide two-layer network at random initialization with a quadratic loss and a small radius, projected gradient ascent on the inner maximization reaches within the square root of the step of a local maximum in polynomially many steps.
rigor: proved
kind: theorem
provenance: published
source: "[[deng2020understanding]]"
locator: "Theorem 3.1"
assumes: ["[[The first layer is Gaussian and the second layer random signs, at a fixed random draw]]", "[[Width above a power of the input dimension]]", "[[A small perturbation radius]]", "[[Small constant learning rate]]", "[[The residual between the label and the output stays between two positive constants]]", "[[The start of the ascent is uniform in the ball]]", "[[Squared loss]]"]
independent-of: [data]
uses: ["[[Projected gradient descent adversary]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Adversarial examples]]"]
review: draft
---

Fix a [[Two-layer network (definition)|two-layer network]] of width $m$ on an input $x \in \mathbb{R}^d$ with label $y$, its weights drawn at random as in [[The first layer is Gaussian and the second layer random signs, at a fixed random draw]], the loss the squared error $\bigl(y - f(x + \delta; \theta)\bigr)^{2}$ of its output $f$ on the perturbed input, and the perturbation set the $\ell_2$ ball of radius $\varepsilon$ around $x$. The inner maximization of [[Adversarial training]] is then the maximization of that loss over the ball, and the [[Projected gradient descent adversary|projected gradient ascent]] iteration ascends the loss and projects back into the ball at every step. Let $m = \Omega(d^{5/2})$, $\varepsilon < \Theta\bigl((\log m)^{-2}\bigr)$ and $\eta < \min\{\Theta\bigl((\log m)^{-2}\bigr), \varepsilon^{2}\}$, with the start drawn uniformly in the ball. Then with high probability, in $O(\eta^{-2})$ steps the iteration outputs a point on the sphere of radius $\varepsilon$ that lies within $O(\eta^{1/2})$ of a local maximum $\delta^\star$ of the loss on the ball. Corollary 3.1 of the source sharpens this: once the iterate is on the sphere and the tangent component of $\partial f$ there is smaller than $\eta^{1/2}$, a learning rate shrunk to zero over time makes the squared distance to the maximum go to zero, and under the schedule of equation (3) of the source, with the learning rate the corollary shrinks to zero over time, the squared distance is of that same order: of order $1$ over the step index, as Remark 3 of the source shows for its concrete schedule ([[deng2020understanding]], Corollary 3.1).

> [!notation]
> - $\delta^\star$ — a local maximum of the loss on the ball: the point the ascent converges to.

The step size of the ascent is the wiki's learning rate $\eta$, and the activation of the hidden units is the softplus, $\varphi(t) = \log(1 + \exp(t))$; the source writes the activation `\sigma` and applies it to the projection $w_j^\top (x + \delta)$ of the perturbed input, where $w_j$ is the weight vector of unit $j$. The perturbation $\delta$ and its radius $\varepsilon$ are the ones of [[Adversarial perturbation]], on the $\ell_2$ ball of radius $\varepsilon$ around $x$.

```quote
Suppose $m=\Omega(d^{5/2})$, there exists $\varepsilon_{\max}(m)=\Theta\big((\log m)^{-2}\big)$ and $\eta_{\max}(m,\varepsilon)=\min\{\Theta\big((\log m)^{-2}\big),\varepsilon^{2}\}$, if $\varepsilon<\varepsilon_{\max}(m)$, for any $\eta<\eta_{\max}(m,\varepsilon)$, with high probability, in $O(\eta^{-2})$ iterations, projected gradient descent will output a point ${\bm{\delta}}_{t}$ on the sphere which is $O(\eta^{1/2})$ close to some local minimum ${\bm{\delta}}^{*}$.
```

## Proof

The source proves it in Section 4 and Appendix A.5 of [[deng2020understanding]]. The proof shows that on the ball the gradient of the loss does not vanish, so that every step of the ascent decreases the loss by at least a constant times $\eta$ (Lemma 4.1), that on the sphere no saddle point traps the trajectory (Lemmas 4.2 to 4.4), and that the trajectory enters a neighbourhood of a local maximum and stays there (Lemma 4.5, Theorem 3.1). The concentration on which the lemmas rest holds with high probability at the width $m = \Omega(d^{5/2})$ and at the radius $\varepsilon < \Theta\bigl((\log m)^{-1/2}\bigr)$ of Lemma A.1: the norm of the gradient of the network on the ball and the angles between the gradients at two points of it are close to their expected values (Appendix A.1 of the source, Lemmas A.1 and A.2, whose thresholds Section 5.1.1 reads as holding at the scale of $\varepsilon$); the radius $\Theta\bigl((\log m)^{-2}\bigr)$ of Theorem 3.1 is the smaller radius that its step-size bound $\eta_{\max}$ needs, not the radius the concentration states.

## Remarks

- **What it says about the conjecture.** The result is about one first-order adversary and says that it finds a local maximum of the inner problem. It does not compare that maximum with the maxima of any other first-order adversary, so on this note's reading it is not evidence for or against [[No first-order adversary beats projected gradient descent]], which is a statement about all first-order adversaries; the source itself never mentions the conjecture. The source reads the result as explaining the observation of [[madry2019towards]] that the inner problem is tractable from the perspective of first-order methods and does not take too many iterations to solve; the reading that this bears on the premise the conjecture rests on is this note's.
- **Where it holds.** The setting is far from the one of the conjecture: a two-layer fully connected network with softplus activations, a quadratic loss, an $\ell_2$ ball, a radius below a threshold that shrinks with the width, weights studied at their random initialization, and a scalar label from an unknown joint distribution. The experiments of the source are on a binary MNIST task on a multi-layer CNN and on simulated two-dimensional data on a two-layer network (Section 5.1 and Appendix B), and in its Conclusions the source says the landscape becomes very complicated in the later phase of training, where using a first-order method is possible to result in a cyclic dynamic (Conclusions of the source) — which is outside the setting of Theorem 3.1.
- **The second threshold.** The source's Theorem 5.1 states that below a second threshold radius the sphere carries a single local optimum with high probability, which the source reads as the global one that its ascent reaches; the threshold is not computed and the theorem is stated informally.
- **The step size.** The rate $O(\eta^{-2})$ and the accuracy $O(\eta^{1/2})$ are in the step size, and the bound on $\eta$ depends on the radius and the width; the source does not compare this with the number of steps that projected gradient descent is run for in practice.
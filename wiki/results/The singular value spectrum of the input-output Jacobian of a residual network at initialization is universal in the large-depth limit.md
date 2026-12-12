---
type: result
summary: In a deep residual network with biunitarily invariant weights, the limiting spectrum of the squared singular values of the input-output Jacobian is universal in the large-depth limit.
rigor: heuristic
provenance: published
source: "[[tarnowski2019dynamical]]"
locator: "Equation (25), with Equation (23)"
assumes: ["[[Biunitarily invariant weights]]"]
independent-of: [data, target, objective, algorithm]
uses: ["[[S-transform]]", "[[Input-output Jacobian]]", "[[Dynamical isometry (definition)]]"]
architectures: []
about: ["[[Vanishing and exploding gradients]]", "[[Free probability and random matrices]]"]
review: draft
---

> [!notation]
> - $a$ — the skip-connection strength of the residual block, the factor of the identity in the block's update.
> - $c$ — the effective cumulant, the average over the layers of the second cumulant $c_2^{(l)}$ of the layer factors.
> - $c_2^{(l)}$ — the second cumulant of layer $l$, the mean squared derivative of the activation at the layer's pre-activations times the squared weight scale.
> - $G$ — the Green's function (Stieltjes transform) of the limiting spectral distribution of the squared singular values of the input-output Jacobian.
> - $z$ — the argument of the transforms, a complex number off the real axis.
> - $J$ — the input-output Jacobian of the residual network at initialization, whose squared singular values the formula gives.

Let a deep residual network of $L$ blocks have the update $x^{(l)} = \varphi(W^{(l)} x^{(l-1)} + b^{(l)}) + a\, x^{(l-1)}$, with every weight matrix $W^{(l)}$ drawn from a biunitarily invariant ensemble — one whose density is invariant under left and right multiplication by orthogonal matrices, which covers the i.i.d. Gaussian and the scaled orthogonal initializations ([[Biunitarily invariant weights]]) — and with the weight variances rescaled by $1/L$ (the matrices by $1/\sqrt{L}$, as the paper does). Write $c = \frac{1}{L}\sum_{l=1}^{L} c_2^{(l)}$ for the effective cumulant, the average of the second cumulants of the layers, computed from the signal-propagation recursion. Then in the large-depth limit $L \to \infty$ at large width, the [[S-transform]] of the squared singular values of the [[Input-output Jacobian]] of the network at initialization is

$$S_{JJ^\top}(z) = \frac{1}{a^{2L}} \exp\left(-\frac{c}{a^2}(1 + 2z)\right),$$

derived to leading order in $1/L$, under the paper's assumption that the variability of $c_2^{(l)}$ across the depth is bounded, with the skip strength $a$ not scaling with $L$ (the paper's conditions for this equation), and the Green's function $G$ of the squared singular values solves

$$a^{2L}\, G(z) = \bigl(z\, G(z) - 1\bigr)\, \exp\left(\frac{c}{a^2}\bigl(1 - 2\, z\, G(z)\bigr)\right),$$

one equation for the whole spectrum that depends on the activation function, the biases and the weight scales only through the single parameter $c$: the spectrum is universal in the large-depth limit.

```quote
This allows us to deduce the form of the $S$-transform, assuming that $a$ does not scale with $L$ [...] $S_{JJ^{T}}(z)=\frac{1}{a^{2L}}e^{-\frac{c}{a^{2}}(1+2z)}.$ [...] an equation for the Green's function characterizing the square singular values of the Jacobian, which can be solved numerically.
```

## Proof

The source derives it in Section III.1 of [[tarnowski2019dynamical]] with the tools of free probability: the layer factors are biunitarily invariant, hence $R$-diagonal in the large-width limit — a fact the source takes from the free-probability literature (its reference [24]) — whose generalized $R$-transform takes a closed form; the rescaling of the weight variances by $1/L$ (the matrices by $1/\sqrt{L}$), keeping only the leading term in $1/L$, and the large-depth limit reduce the exact equation for the $S$-transform of one layer factor to a quadratic, whose solution is the exponential above to leading order, and the substitution $z \to z R(z)$ together with the relation between the $R$- and $S$-transforms gives the equation for the Green's function.

## Remarks

- The result is stated for the simple fully connected residual network of the source, with one residual block per layer; the source remarks that the analysis extends to networks whose skip connections bypass more than one fully connected block, with $L$ replaced by the number of skip connections.
- The universality is in the large-depth limit at large width, and it is a limit of the spectrum, not a finite-depth statement: the source checks the equation against simulations of residual networks of $L = 10$ and $20$ blocks on CIFAR-10, initializing the weights of each activation so that the effective cumulant is the same ($c = 0.125$), and finds that the empirical spectrum then does not depend on the activation function or on the number of blocks.
- The derivation is a derivation in the limit: the source rescales the weight variances by $1/L$ and keeps "only the leading term in $1/L$" in its Eq. (20), uses $\log(1+x)\approx x$ in Eq. (22), and its own account is that "the final results of the theoretical calculations are derived in the limit $L,N\to\infty$" (Section I.2), calling the final equation an "asymptotic theoretical result" (its Fig. 1 caption); the note's `rigor: heuristic` records that.
- The condition on the weights covers the Gaussian and the scaled orthogonal ensembles but not an arbitrary i.i.d. ensemble: biunitary invariance is what makes the layer factors $R$-diagonal and gives the closed form of their $R$-transform ([[Biunitarily invariant weights]]).
- Unlike the Jacobian of a fully connected network, where [[pennington2017resurrecting]] show the spectrum spreads with the depth even at criticality — its Section 2.5.1 shows the largest singular value and the variance of the spectrum growing linearly with the depth at criticality for Gaussian ReLU and hard-tanh networks — the residual network can achieve [[Dynamical isometry]]: with the weight variances tuned so that the effective cumulant is small, every singular value of the Jacobian concentrates near one, for any activation function. The source states the contrast itself, "ResNets, in contrast to fully connected networks, can achieve dynamical isometry for many different activation functions" (Section IV.1), and cites [[pennington2017resurrecting]] (its [28]) for the feed-forward analysis of the singular value distribution and for the importance of dynamical isometry at initialization; the pairing of the two results as a contrast is this wiki's own.
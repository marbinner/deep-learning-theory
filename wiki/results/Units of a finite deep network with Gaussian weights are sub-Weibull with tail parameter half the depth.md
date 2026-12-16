---
type: result
summary: In a feedforward Bayesian network with centred Gaussian weights of a common variance, the marginal prior of any hidden unit, before or after the activation, is sub-Weibull with tail parameter half its layer index.
rigor: proved
kind: theorem
provenance: published
source: "[[vladimirova2019understanding]]"
locator: "Theorem 3.1"
assumes: ["[[Gaussian prior on the weights]]", "[[Activation with an extended envelope]]", "[[One fixed input example]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
independent-of: [target, objective, algorithm, regime]
review: draft
---

Consider a feedforward Bayesian neural network with $L$ hidden layers, whose weights, biases included, are independent centred Gaussian of a common variance (written `σ_w^2` in the source), and whose activation $\varphi$ has [[Activation with an extended envelope|an extended envelope]]. Then, conditional on the input $x$, the marginal prior distribution of every unit, pre- or post-activation, of the $\ell$-th hidden layer is sub-Weibull with optimal tail parameter $\theta = \ell/2$: there is a constant $C$ such that for every $\rho > 0$ and every unit $j$ of layer $\ell$,

$$\mathbb{P}\bigl(\lvert u^{(\ell)}_j \rvert \ge \rho\bigr) \le C \exp\bigl(-\rho^{2/\ell}\bigr),$$

and no smaller tail parameter works, the moments of the unit growing as $\mathbb{E}\lvert u^{(\ell)}_j \rvert^k \asymp k^{\ell/2}$. The first hidden layer is therefore sub-Gaussian, the second sub-exponential, and the tails grow heavier with the depth of the layer.

```quote
Consider a feed-forward Bayesian neural network with Gaussian priors (2) and with nonlinearity $\phi$ satisfying the extended envelope condition of Definition 3.1. Then conditional on the input $\boldsymbol{x}$, the marginal prior [...] induced by forward propagation (1) on any unit (pre- or post-nonlinearity) of the $\ell$-th hidden layer is sub-Weibull with optimal tail parameter $\theta=\ell/2$. [...] where a subW distribution is defined in Definition 3.3, and $U_{m}^{(\ell)}$ is either a pre-nonlinearity $g_{m}^{(\ell)}$ or a post-nonlinearity $h_{m}^{(\ell)}$.
```

> [!notation]
> - $u^{(\ell)}_j$ — the value of unit $j$ of the $\ell$-th hidden layer, before or after the activation; the source writes `g` before and `h` after.
> - $C$ — the constant of the tail bound, depending on the layer and on the input but not on the unit or on $\rho$.
> - $\rho$ — the threshold of the tail probability.

## Proof

In the source: induction on the layer index through the moment equivalence $\lVert u^{(\ell)} \rVert_k \asymp k^{\ell/2}$, using the non-negative covariance between hidden units of Theorem 3.2 of the source and the extended envelope property, whose Lemma 3.1 makes the $k$-th norm of the activation asymptotically equivalent to that of its argument: the source writes this for its own activation function, with $\asymp$ in the sense of its Definition 3.2, so the two sequences are bounded above and below by fixed constants and are not equal. The tail bound then follows from the moment characterization of the optimal sub-Weibull parameter.

## Remarks

- The source counts the layers as $\ell = 1, \dots, L$ and includes the biases in the same Gaussian of variance $\sigma_w^2$; its Eq. (1) is the architecture of the wiki's [[Multilayer perceptron]] with the activation applied after the affine map.
- For a bounded activation, such as the sigmoid or the tanh, the units are bounded and hence sub-Gaussian at every layer (Remark 3.1 of the source); the growth of the tail parameter with depth needs the activation to grow at least linearly in one direction.
- The result is about the marginal prior at a fixed input, before any data enters. [[zavatoneveth2021exact]] give the exact marginal priors of a related setting and show that their large-width Edgeworth approximation is sub-Gaussian, and so does not capture the depth-dependent heaviness of the tails of the true finite-width prior.
- The source also notes in Remark 3.2 that normalization layers, decomposed into elementary operations, do not change the tail parameter.
- The source extends the result to convolutional networks in Section 3.4: Proposition 3.1 shows that max pooling and averaging do not change the optimal tail parameter, and Corollary 3.1 states that a unit of the $\ell$-th hidden layer of a convolutional network with convolutional, pooling and fully connected layers is sub-Weibull with $\theta = \ell/2$, where $\ell$ counts the convolutional and fully connected layers.

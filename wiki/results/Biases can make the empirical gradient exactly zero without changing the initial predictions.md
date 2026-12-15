---
type: result
summary: "At zero readout, small bias changes can place an odd-target network at a stationary point of its empirical loss without changing any initial predictions."
kind: theorem
rigor: proved
assumes: ["[[Zero readout and hidden biases for an odd target]]", "[[Independent examples from a finite law]]", "[[Fixed finite width]]", "[[Gradient descent (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Sparse parity]]", "[[Saddle-to-saddle dynamics]]"]
review: draft
---

Use [[Zero readout and hidden biases for an odd target]] as a **reference** initialization, with the input law, target, width and incoming weights fixed as $n\to\infty$. Suppose each diagonal entry of the [[A trainable bias exposes an odd target at second order|population mixed correlation matrix]] $D$ is nonzero. Draw [[Independent examples from a finite law|independent examples]].

With probability tending to one, changing only the hidden biases gives **an exact empirical stationary point** with the same zero function. There is a unique such change in a fixed sufficiently small neighborhood in bias space. Its norm times $\sqrt n$ is bounded in probability. This stationary point is a [[Strict saddle|strict saddle]] of the sample objective. Unperturbed [[Gradient descent (definition)|full-batch gradient descent]] starting there stays there for every step size.

For [[ReLU]], write $\hat u$ for the negative empirical readout gradient at the reference and $\hat D$ for the sample counterpart of $D$. The change

$$b_j=-\hat u_j/\hat D_{jj}$$

works at any sample size if each denominator is nonzero and the signs of all preactivations on the support stay strictly unchanged.

> [!notation]
> - $z_j(x)$ — scaled input to unit $j$ before adding its bias.
> - $\hat u$, $\hat u_\perp$ — initial negative gradient in the readout and its part perpendicular to the all-ones vector.
> - $\hat D$ — diagonal of scaled sample correlations between labels and activation derivatives.

## Proof

At zero readout, the hidden derivatives vanish for every choice of the biases. The negative readout gradient in unit $j$ depends only on its own bias $s$, through

$$\hat v_j(s)=\frac{1}{n\sqrt{m}}\sum_i y_i\varphi(z_j(x_i)+s).$$

At zero its expectation is zero by oddness and orthogonality. Its derivative there has expectation $D_{jj}$. Since the support is finite and the activation is locally smooth, on a small fixed interval around zero the empirical derivatives converge uniformly in probability to their expectations. Indeed the uniform difference is bounded by a constant times the sum of absolute atom frequency errors. Shrink the interval so that each population derivative has constant sign and magnitude at least $|D_{jj}|/2$. With probability tending to one every empirical derivative there has the same sign and magnitude at least $|D_{jj}|/4$.

The sample averages $\hat v_j(0)=\hat u_j$ have variance of order at most $1/n$. On the derivative event and for small enough $|\hat u_j|$, monotonicity and the intermediate value theorem give a unique root at distance at most $4|\hat u_j|/|D_{jj}|$ from zero. This holds simultaneously for the fixed number of units. With ReLU, $\hat v_j(s)$ is exactly affine while activation signs stay fixed, giving the stated formula.

At the roots the second derivative in the bias alone is zero, since the zero readout makes the prediction independent of the bias. The mixed readout and bias derivative equals $-\hat v_j'(b_j)$, nonzero. The determinant of this two-coordinate Hessian block is negative. Thus the full Hessian has a negative direction even though the empirical gradient vanishes. ∎

> [!notation]
> - $s$, $\hat v_j$ — trial bias and negative empirical readout derivative in unit $j$.

## Remarks

This is a data-dependent initialization. A minibatch update need not vanish there. Even a full-batch implementation can leave the saddle after numerical roundoff, so evaluating the residual at the constructed point tests a different claim from indefinite stationarity in floating point.

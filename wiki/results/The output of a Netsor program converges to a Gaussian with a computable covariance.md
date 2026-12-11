---
type: result
summary: The normalized output of a tensor program converges in distribution to a Gaussian whose covariance is an expectation of the output nonlinearities under the program's limiting Gaussian vector.
rigor: proved
kind: corollary
provenance: published
source: "[[yang2019tensor]]"
locator: "Corollary 5.5"
assumes: ["[[Gaussian input vectors in a tensor program]]", "[[Gaussian weight matrices with variance scaled by the width]]", "[[Controlled nonlinearity]]", "[[All dimensions of a tensor program are equal]]"]
independent-of: [target, objective, algorithm]
review: draft
---

Under the conditions of [[The Netsor Master Theorem]], with all dimensions of the program equal to $m$ as in Theorem 5.4 of the source, suppose the program outputs the tuple $(v^\top u^1/\sqrt{m}, \dots, v^\top u^k/\sqrt{m})$, where $v$ is an input G-var with independent entries of variance $\sigma_v^2$, used nowhere else in the program and sampled independently of every other input G-var, and each $u^i = \varphi^i(g^1, \dots, g^M)$ is an H-var obtained from the G-vars by the coordinatewise function $\varphi^i$. Then the output vector converges in distribution to $\mathcal{N}(0, K)$ with

$$K_{ij} = \sigma_v^2\,\mathbb{E}_{Z\sim\mathcal{N}(\mu_{\mathcal{C}},\Gamma_{\mathcal{C}})}\varphi^i(Z)\,\varphi^j(Z),$$

where $\mu_{\mathcal{C}}$ and $\Gamma_{\mathcal{C}}$ are the mean and covariance that the recursion of [[The Netsor Master Theorem]] gives.

```quote
Adopt the same assumptions and notations as in Theorem 5.4. If the program outputs $(v{}^{\top}x^{1}/\sqrt{n},\ldots,v{}^{\top}x^{k}/\sqrt{n})$, where [...] $v:\mathsf{G}(n),v_{\alpha}\sim\mathcal{N}(0,\sigma_{v}^{2}),$ is an input G-var not used elsewhere in the program and is sampled independently from all other G-vars, and [...] $x^{i}$ was introduced as $x^{i}:=\phi^{i}(g^{1},\ldots,g^{M})$ then the output vector converges in distribution to $\mathcal{N}(0,K)$.
```

## Proof

In the source, Section 5: conditionally on the H-vars, the output is Gaussian with a covariance that the Master Theorem shows converges to the constant $K$, and a Gaussian whose covariance converges to a constant converges in distribution to the Gaussian with that covariance (Proposition G.4 of the source).

## Remarks

- This is the step that turns the master theorem into a kernel: the covariance of the limiting Gaussian process is the expectation of a product of two nonlinearities under the program's own Gaussian vector.
- The kernel is positive semidefinite, since it is a covariance.
- The source writes the output as `v^\top x^i/\sqrt{n}` and the kernel as `K`; this note keeps $K$ for the kernel and writes the vectors as $u^i$, because $x$ is an input throughout the wiki.
- The source states the corollary for the case in which all dimensions are equal; the version with dimensions that differ follows by applying the master theorem of Appendix F in the same way.

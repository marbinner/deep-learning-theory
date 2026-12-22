---
type: assumption
summary: The model is trained to recover clean tokens from a sequence in which tokens were masked or replaced at random, with a loss that comes from a variational bound on the likelihood.
axis: objective
source: "[[favero2025bigger]]"
locator: "Section 2 and Appendix B"
architectures: ["[[Diffusion models]]"]
review: draft
---

The data are sequences of tokens. The forward process corrupts them step by step: in **masked** diffusion a token is replaced by a mask symbol with some probability, and in **uniform** diffusion it is replaced by a random token. The model is given the corrupted sequence and the noise level and predicts the distribution of the clean tokens. The training loss comes from a variational bound on the negative log-likelihood of the data.

```quote
Training is performed by minimizing a variational bound on the negative log-likelihood of the data [...] The most popular for text is masked diffusion with an absorbing state, which progressively randomly masks tokens in the forward process. Another common choice is uniform diffusion, where in the forward process, tokens can flip to any other symbol with some probability depending on the noise level. In both cases, the model learns the posterior $q(x_{0}|x_{t})$ – the discrete analog of the score.
```

## Remarks

- [[Denoising score matching]] is the counterpart for inputs with Gaussian noise. The two objectives share one property that matters for memorization: on a finite training set, a perfect minimizer generates only training examples (Section 2 of the source).

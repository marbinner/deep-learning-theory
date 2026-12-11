---
type: paper
title: "QSGD: Communication-Efficient SGD via Gradient Quantization and Encoding"
authors: [Dan Alistarh, Demjan Grubic, Jerry Li, Ryota Tomioka, Milan Vojnovic]
year: 2017
venue: Advances in Neural Information Processing Systems 30 (NeurIPS)
arxiv: "1610.02132"
summary: Introduces stochastic quantization of gradients, proves the quantized update stays unbiased with a variance bound, and reports that 4-bit or 8-bit quantized gradients recover full-precision accuracy on ImageNet, CIFAR-10 and AN4.
review: draft
---

## What it shows

- Introduces stochastic quantization $Q_s$ of a gradient vector: each coordinate is mapped to one of $s$ uniformly spaced levels between $0$ and $1$ of the gradient norm, chosen at random with probabilities that keep the coordinate's value in expectation, so the quantized vector stays unbiased and pays a variance bound of $\min(n/s^2, \sqrt{n}/s)$ times the squared gradient norm, where $n$ is the number of coordinates (Section 3.1, Lemma 3.1, Theorem 3.2).
- Encodes the quantized vector as the norm, the signs and Elias codes of the level indices, so the number of bits per gradient is $(3 + (\frac{3}{2} + o(1))\log(\frac{2(s^2+n)}{s(s+\sqrt{n})}))(s(s+\sqrt{n})) + 32$ in expectation, and at most $2.8n + 32$ bits in the dense regime $s = \sqrt{n}$ (Section 3.1, Corollary 3.3).
- Proves that parallel SGD on $M$ workers with stochastic gradients of second moment bound $G$ reaches excess risk at most $\varepsilon$ in $T = O(D^2 \max(2G/(M\varepsilon^2), U/\varepsilon))$ iterations (Theorem 2.1, Corollary 2.2), where $D$ bounds the distance of the iterates from the initialization and $U$ the smoothness of the objective, and that QSGD with step size $1/(U + \sqrt{M}/\gamma)$ and the variance bound $G' = \min(n/s^2, \sqrt{n}/s)\, G$ keeps the same form of the rate with $G'$ in place of $G$ (Theorem 3.4, smooth convex case).
- Proves for smooth possibly non-convex objectives that QSGD with quantization level $s$, constant step size $O(1/U)$ and stochastic gradients of second moment bound $G$ has a random stopping time at which the mean square gradient norm obeys $\frac{1}{U}\mathbb{E}\lVert \nabla f(x) \rVert^2 = O(\sqrt{U(f(x_1) - f^\star)/N} + \min(n/s^2, \sqrt{n}/s)\, G / U)$ (Theorem 3.5).
- Quantizes variance-reduced SGD as well (QSVRG) with the same convergence bound as full-precision SVRG and lower communication per epoch (Section 3.3, Theorem 3.6).
- Reports experiments on ImageNet, CIFAR-10, MNIST and AN4 on up to 16 GPUs that 4-bit or 8-bit quantized gradients recover or slightly improve full-precision accuracy — AlexNet 60.05% against 59.50% top-1, ResNet50 74.76% against 74.68%, ResNet152 76.74% against 77.0% at 8-bit, LSTM on AN4 81.15% against 81.13% — with end-to-end training speedups of 1.10 to 2.05 times on 8 GPUs (Section 5, Table 1); the more aggressive settings lose accuracy, 4-bit with bucket size 8192 loses 0.68% top-1 on AlexNet and 2-bit with bucket size 64 loses 1.73% top-1 (Section 5).
- Reads quantization as a source of zero-mean noise added to the gradients and suggests this is why it does not hurt accuracy, noting consistency with recent work on the benefits of adding noise to gradients (Section 5).

## Limits

- The convergence theorems are for the abstract quantization and encoding on smooth convex or smooth possibly non-convex objectives with stochastic gradients of bounded second moment; the experiments are on deep networks with non-convex objectives and the paper says its implementations depart from the algorithm description, using buckets of fixed size and scaling by the maximum value rather than the norm (Section 4).
- The experiments use one implementation on one cluster with one set of hyperparameters optimized for the full-precision variant, and the paper says the bucket sizes were chosen to ensure good convergence but not carefully tuned (Section 5).
- The claim that quantization acts as a source of zero-mean noise is the paper's reading of its own experiments, consistent with prior work it cites but not proved here (Section 5).

> [!notation]
> - $Q_s$ — the stochastic quantization with $s$ levels: the map that replaces each coordinate of a gradient by a random level of the gradient norm.
> - $s$ — the number of quantization levels of the stochastic quantization: the parameter that sets how much noise the quantized gradient carries.
> - $G$ — the bound on the second moment of the stochastic gradient in this paper's theorems; $G'$ the bound on that of the quantized gradient.
> - $\varepsilon$ — the target accuracy the parallel stochastic gradient descent of this paper is measured against.
> - $T$ — the number of iterations of the parallel stochastic gradient descent of this paper's theorems.
> - $N$ — the number of steps on which the random stopping time of the non-convex theorem is supported.
> - $D$ — the bound on the distance of the iterates of the parallel stochastic gradient descent from their initialization.
> - $U$ — the smoothness constant of the objective of this paper's theorems.
> - $\gamma$ — the constant of the smoothness of the objective in the step size of the theorems, $\eta = 1/(U + \sqrt{M}/\gamma)$ in the theorems' own notation.
> - $M$ — the number of workers that run the parallel stochastic gradient descent of this paper's theorems.
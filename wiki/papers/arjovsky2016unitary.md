---
type: paper
title: "Unitary Evolution Recurrent Neural Networks"
authors: ["Martin Arjovsky", "Amar Shah", "Yoshua Bengio"]
year: 2016
venue: "Proceedings of The 33rd International Conference on Machine Learning, PMLR 48:1120-1128"
arxiv: "1511.06464"
summary: Bounds the back-propagated gradient of a recurrent network with orthogonal transition matrices by the product of activation derivatives, and constructs a trainable unitary recurrent network.
review: draft
---

## What it shows

- If every state-to-state matrix $W_k$ is orthogonal, then the norm of the gradient with respect to an earlier hidden state is at most its norm at the last step times the product of the norms of the diagonal matrices of activation derivatives (Section 2, Eqs. (2) and (3)).
- Since a diagonal matrix of activation derivatives has norm equal to the largest absolute derivative, a derivative bounded by one in absolute value gives a gradient norm that never grows with the number of steps; with the ReLU activation this holds for a network of arbitrary depth (Section 2, Eq. (4)).
- If the absolute derivative is bounded below one, the same bound makes the gradient vanish exponentially with the number of steps (Section 2).
- Constructs a unitary recurrent weight matrix as a product of simple unitary matrices, with $O(n \log n)$ computation and $O(n)$ memory in the state dimension $n$, and trains it in the complex domain (Sections 3 and 4).
- Reports experiments on the copying-memory problem, the adding problem and pixel-by-pixel MNIST: the unitary network solves copying memory at lags of up to 500 steps, where the LSTM beats the baseline only at lag 100 and stays at the memoryless baseline at the longer lags, is comparable to the LSTM on the adding problem, is better than the LSTM on permuted pixel-by-pixel MNIST and worse on the unpermuted order (Section 5, Figures 1 to 3).

## Limits

- The bound is an upper bound on the gradient norm; it says nothing about whether the gradient points in a useful direction, and the paper does not claim that orthogonal weights make training easy by themselves.
- The parameterization enforces unitarity throughout training; the experiments are on synthetic sequence tasks and pixel-by-pixel MNIST, and the complex-valued model is implemented with real arithmetic.
- The bound requires the transition matrices to be orthogonal at every step, which is a condition on the trained parameters, not only on their initialization.
- The paper does not prove that the unitary parameterization reaches the global minimum of any task, and its experiments compare test accuracy, not the spectrum of the gradient.

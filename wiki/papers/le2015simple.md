---
type: paper
title: "A Simple Way to Initialize Recurrent Networks of Rectified Linear Units"
authors: ["Quoc V. Le", "Navdeep Jaitly", "Geoffrey E. Hinton"]
year: 2015
venue: arXiv preprint
arxiv: "1504.00941"
summary: Initializes the recurrent weight matrix of a rectified-linear recurrent network at the identity, which keeps the backpropagated derivatives of the hidden states constant, and reports the network matches a standard LSTM on four benchmarks.
review: draft
---

## What it shows

- Section 2: a recurrent network of rectified linear units whose recurrent weight matrix is initialized at the identity matrix and whose biases are zero, an "IRNN", copies the previous hidden vector at every step and holds its state indefinitely in the absence of input; scaling the identity by a small scalar lets it forget long-range effects.
- Section 4: on the adding problem for sequences of length up to 400 and on pixel-by-pixel MNIST, the IRNN converges as well as a standard LSTM with its forget gate, and on TIMIT phoneme recognition the scaled iRNN is comparable to the LSTM; on a one-billion-word language modelling task its performance is closer to the LSTM's than to the plain RNNs', though Section 3 says the IRNN gives results comparable to the equivalent LSTM there. On TIMIT the identity is scaled by $0.01$, and the paper says the full identity gave slow convergence, worse results and sometimes divergence there.

## Limits

The comparison is against a standard LSTM implementation whose hyperparameters the authors say they did not tune much beyond a grid search over the initial forget-gate bias, and on TIMIT the best models are the five-layer bidirectional LSTMs, which the paper says outperform all the other models on that task. The paper states no theorem: the claim that the backpropagated error derivatives of the hidden units remain constant under identity initialization is asserted about the architecture and not proved.

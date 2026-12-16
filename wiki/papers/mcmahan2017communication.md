---
type: paper
title: "Communication-Efficient Learning of Deep Networks from Decentralized Data"
authors: ["H. Brendan McMahan", "Eider Moore", "Daniel Ramage", "Seth Hampson", "Blaise Agüera y Arcas"]
year: 2017
venue: "Proceedings of the 20th International Conference on Artificial Intelligence and Statistics (AISTATS), PMLR 54"
arxiv: "1602.05629"
summary: Introduces federated averaging, which has clients take several local SGD steps between rounds of communication and averages their models on a server, and reports 10 to 100 times fewer communication rounds.
review: draft
---

## What it shows

- Defines federated optimization: a fixed set of clients each with a local dataset, a fraction of clients selected each round, and communication the dominant cost (Section 1, "Federated Optimization").
- Defines FederatedAveraging (FedAvg): each selected client takes `E` local epochs of minibatch SGD at minibatch size `B`, and the server averages the returned models weighted by the number of local examples; the algorithm has FedSGD at one end of its family, with `E=1` and the whole local dataset as one batch (Section 2 and Algorithm 1).
- Reports that averaging the parameters of models trained from a shared initialization on disjoint data gives a model whose loss on the whole training set is lower than either parent's; averaging models trained from different random initializations can give an arbitrarily bad model (Section 2 and Figure 1).
- Reports in the Abstract a reduction in the required communication rounds by 10 to 100 times compared to synchronized stochastic gradient descent, over MNIST with a two-layer perceptron and a convolutional network, CIFAR-10 with a convolutional network, and a character-level and a word-level LSTM; the tables report the speedups against their own baselines, which are not all synchronized SGD (Abstract, and Tables 1 to 3).
- Reports that the speedup is smaller on a pathologically non-IID partition of MNIST than on an IID one, and that with many local epochs FedAvg can plateau or diverge on the Shakespeare LSTM (Section 3, "Increasing computation per client" and "Can we over-optimize on the client datasets?").

## Limits

- The evidence is empirical: the paper proves no convergence rate and no guarantee that averaging models helps.
- The comparison is against synchronized SGD and FedSGD under one tuned learning rate per setting, on datasets of modest size; the large-scale language-model experiment explores learning rates less thoroughly than the others — the paper says it "did not explore hyper-parameters as thoroughly" and explored "a variety" of rates for FedAvg and the baseline FedSGD, while the MNIST runs use a grid of typically 11–13 learning rates (Section 3, "Large-scale LSTM experiments" and "Increasing computation per client").
- The paper's conjecture that averaging gives a regularization benefit like dropout's is not tested (Section 3, "Increasing computation per client").

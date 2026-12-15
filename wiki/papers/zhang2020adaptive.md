---
type: paper
title: "Why are Adaptive Methods Good for Attention Models?"
authors: [Jingzhao Zhang, Sai Praneeth Karimireddy, Andreas Veit, Seungyeon Kim, Sashank J. Reddi, Sanjiv Kumar, Suvrit Sra]
year: 2020
venue: "Advances in Neural Information Processing Systems 33 (NeurIPS 2020), https://proceedings.neurips.cc/paper_files/paper/2020/hash/b05b57f6add810d3b7490866d74c0053-Abstract.html"
arxiv: "1912.03194"
summary: Reports heavy-tailed gradient noise for BERT on text and not for ResNet50, proves clipped gradient descent optimal under noise with a bounded low-order moment, and reports that clipping speeds up BERT training.
review: draft
---

## What it shows

- The distribution of the norm of the gradient noise, the difference between a minibatch gradient and the gradient on the dataset, is heavy-tailed at initialization for BERT on the Wikipedia and Books corpus and concentrated for ResNet50 on ImageNet; the empirical variance of the minibatch gradient falls with the minibatch size on ImageNet and does not on BERT up to $10^7$ examples (Section 2, Figure 1).
- An attention model and a ResNet, each trained on Wikipedia and on synthetic Gaussian input, give a heavy-tailed noise distribution for the attention model on both inputs, and a concentrated one for the ResNet on the Gaussian input only (Section 5.3, Figure 4).
- Under the assumption that the stochastic gradient noise has a bounded moment of some order between one and two, which allows an infinite variance, clipped gradient descent converges at a rate in the number of steps that matches a lower bound for every such order; plain stochastic gradient descent with a step size that does not depend on the gradient does not converge: its expected squared gradient is infinite on a quadratic (Assumption 1, Remark 1, Theorem 2, Theorem 4, Theorem 6).
- On a 6-layer Transformer-XL trained on PTB and on BERT pretraining, global gradient clipping speeds up SGD with momentum but leaves a large gap to Adam; coordinate-wise clipping brings SGD with momentum to about the level of Adam, and adaptive coordinate-wise clipping with an exponential moving average of the moment (ACClip) reaches a lower validation loss than Adam on BERT of 6, 12 and 24 layers (Section 5, Figures 3 and 4, Tables 2 and 3).
- RMSProp can be written as adaptive coordinate-wise clipping with a particular threshold and step size, up to a factor of two in the effective step (Section 6).

## Limits

- The theoretical result is about the noise of the stochastic gradient and not about transformers: the bound assumes an $L$-smooth objective and noise with a bounded low-order moment, and says nothing about the objective being a transformer loss or about the distribution of the noise that a transformer produces.
- The measurement of heavy tails is of the noise at fixed parameters at initialization and at a few points of training, for BERT and a ResNet built by removing the attention modules; it does not identify which part of the architecture produces the tail, and the paper's own Section 5.3 reports that both the architecture and the data distribution affect it.
- The comparison with Adam is on BERT pretraining and fine-tuning and on a small Transformer-XL, with the learning rates and hyperparameters of each method tuned by the authors; [[kunstner2023noise]] reports that the gap is not reduced by removing minibatch noise, which the paper does not test.
- The claim that clipping addresses heavy-tailed noise does not say that clipping closes the gap: the paper reports that it does not, and introduces coordinate-wise clipping for that.
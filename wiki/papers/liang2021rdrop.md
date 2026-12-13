---
type: paper
title: "R-Drop: Regularized Dropout for Neural Networks"
authors: [Xiaobo Liang, Lijun Wu, Juntao Li, Yue Wang, Qi Meng, Tao Qin, Wei Chen, Min Zhang, Tie-Yan Liu]
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (NeurIPS 2021)"
arxiv: "2106.14448"
summary: "Introduces R-Drop, which passes each example through a network twice with independent dropout masks and adds the bidirectional Kullback-Leibler divergence of the two output distributions to the loss."
review: draft
---

## What it shows

- Defines R-Drop: for each training example the network is run twice, the two passes drawing independent dropout masks and so defining two sub-models, and the training objective adds to the negative log-likelihood of the two passes the bidirectional Kullback-Leibler divergence between their output distributions, with a coefficient that the paper writes `α` (Section 2.1, Eqs. (1)-(4)).
- Implements the two passes by repeating the input in the batch dimension, as `[x_i; x_i]`, so that one forward pass of a doubled mini-batch gives both distributions; the paper reports about 1.1 times the per-step cost of training on the same doubled batch without the divergence term (Section 2.2, Algorithm 1; Appendix C.1).
- States Proposition 2.1: for a linear model `softmax(Norm(w^T x))` whose normalization layer normalizes the rows of the weight matrix to one, and under the constraint that the mean bidirectional Kullback-Leibler divergence between two dropout sub-models is at most `ε`, the difference between the empirical negative log-likelihood of the full model and its expectation over dropout sub-models is at most `c` times the square root of `ε`, where `c` is a constant from the Lipschitz constant of the softmax (Section 2.3, Eq. (6); Appendix B).
- Reports experiments on five tasks and eighteen datasets: neural machine translation on eight IWSLT tasks, where Table 1 shows improvements between 1.1 and 2.8 BLEU (the text says more than 2.0 on the eight tasks), and WMT14 English-to-German at 30.91 and English-to-French at 43.95 BLEU with the vanilla Transformer (Section 3.1, Tables 1 and 2); GLUE fine-tuning, where the average rises from 82.85 to 84.06 for BERT-base and from 88.93 to 89.73 for RoBERTa-large (Section 3.2, Table 3); CNN/DailyMail abstractive summarization with BART, where ROUGE-1 rises from 44.16 to 44.51 (Section 3.3, Table 4); WikiText-103 language modelling, where the test perplexity falls from 26.62 to 24.94 for the Transformer decoder and from 18.87 to 18.07 for the Adaptive Input Transformer (Section 3.4, Table 5); and CIFAR-100 and ImageNet classification with ViT-B/16 and ViT-L/16, where top-1 accuracy rises by 0.65 and 0.41 points on CIFAR-100 and by 0.41 and 0.42 points on ImageNet (Section 3.5, Table 6).
- Studies the number of steps between R-Drop applications (Section 4.2), the extension to `m` distributions (Section 4.3), two different dropout rates for the two passes (Section 4.4) and the coefficient `α` (Section 4.5), and compares R-Drop with a doubled batch size, with the loss without the divergence term, with the hidden-state regularizer FD, and with deep ensembling and weight averaging (Appendix C.1, C.2, C.4 and C.5); it discusses ELD in Sections 2.4 and 5 but does not compare it experimentally.

## Limits

- The theory is a bound for a linear model under a constraint on the mean divergence of its dropout sub-models; the paper states no theorem for the deep networks of its experiments (Section 2.3, Appendix B).
- R-Drop is applied to pre-trained models only in the GLUE, summarization and Vision Transformer experiments, which fine-tune BERT-base and RoBERTa-large, BART and ViT; the translation experiments train the vanilla Transformer on IWSLT and WMT and the language-modelling experiments train a Transformer decoder and the Adaptive Input Transformer on WikiText-103, and the paper leaves applying R-Drop during pre-training as future work (the footnote to Section 3.2 and Section 6).
- The main experiments are on Transformer-based models, and Section 6 says that the paper focused on them and leaves other architectures, such as convolutional networks, as future work. Appendix C.4 is an exception: it adds R-Drop to the ResNet of the released code that FD used, on an image-classification task that the appendix text calls CIFAR-10, and Table 11 gives it an accuracy of 78.13 in a column headed CIFAR-100.
- The coefficient `α` is set per task: 5 for translation, one of 0.1, 0.5 and 1.0 for the GLUE tasks, 0.7 for summarization, 0.6 for image classification, and 1.0 for language modelling, the last of which the paper sets without tuning (Sections 3.1-3.5, Appendix A.4, Table 9); the paper reports that it is a sensitive hyper-parameter for each GLUE task (Appendix A.4).

---
type: paper
title: "Incorporating Nesterov Momentum into Adam"
authors: [Timothy Dozat]
year: 2016
venue: "ICLR 2016 Workshop Track"
url: "http://cs229.stanford.edu/proj2015/054_report.pdf"
aliases: ["Dozat 2016"]
summary: Introduces NAdam, which applies Nesterov's accelerated gradient to Adam by evaluating the first moment one step ahead of the bias correction, and compares it with eight other optimizers on word2vec, MNIST and a Penn Treebank LSTM.
review: draft
---

## What it shows

- Rewrites Nesterov's accelerated gradient so that the momentum of the next step enters the update of the current one: the direction becomes the current gradient plus the momentum vector of the next step, in place of the momentum vector alone (Section 3.1, Algorithm 7).
- Applies the rewrite to [[Adam]]. The denominator of Adam's step depends on the current gradient, so the trick is not available as the algorithm stands; the source replaces the second-moment estimate of the current step by that of the preceding step in the first term of the update, which it says costs little accuracy because the second-moment rate is normally above 0.9, and the first term then no longer depends on the gradient (Section 3.2, between Eqs. (3) and (4)).
- Gives the final form, Nesterov-accelerated adaptive moment estimation (NAdam), in Algorithm 8: two decayed averages; a bias-corrected gradient and a bias-corrected first moment, the second corrected for the step after the one it holds; a direction that combines the two; and a step whose denominator is the square root of the bias-corrected second moment plus the constant. The corrections of the gradient and of the first moment divide by one minus a product of the first-moment rates over the steps so far, and the correction of the second moment divides by one minus the $t$-th power of the second-moment rate.
- Compares nine algorithms — GD, Momentum, NAG, RMSProp, Adam, Nadam, MaxaProp, AdaMax and Nadamax — on word2vec embeddings, a two-layer convolutional network on MNIST and a two-layer LSTM with 200 cells per layer on the Penn Treebank. All used the second-moment rate $\nu = 0.999$, the constant $\varepsilon = 10^{-8}$, a first-moment rate that rises towards $\mu = 0.99$ along the schedule $\mu_t = \mu (1 - 0.5 \times 0.96^{t/250})$ and initialization bias correction; only the learning rate differed (Section 4).
- Reports test loss 0.284 for Nadam on word2vec, the lowest of the nine (Adam 0.325, RMSProp 0.316, gradient descent 0.368); test loss 0.0183 on MNIST, where RMSProp reaches 0.0172 and Adam 0.0175 although Nadam has the lowest development error; and test perplexity 105.5 on the language model, against 111.0 for Adam and 100.8 for gradient descent (Figures 1, 2 and 3).
- Concludes that the improvement of Nadam over Adam is "fairly dramatic" in most cases of the comparison, while Nadam "wasn't always the best algorithm to chose" (Conclusion).

## Limits

- The paper contains no convergence analysis. It argues that Nesterov momentum is preferable to classical momentum from the bound of Nesterov and the experiments of Sutskever et al., and compares the algorithms empirically.
- The Nesterov step is not exact in Adam: it rests on replacing the second-moment estimate of the current step by the preceding one, which the source justifies by the size of the second-moment rate and the small difference between consecutive estimates, not by an argument that the replacement changes nothing.
- The benchmarks are small and the hyperparameters were not tuned per task apart from the learning rate. On MNIST all momentum-based methods had a higher test loss than their counterparts without momentum, and on the language model the RMSProp-based methods did worse than plain momentum; the source calls the results "a little messy" and suggests that model size, the ease of the task, dropout noise or slight overfitting may explain the MNIST ordering (Sections 4 and 5).
- The version opened is the report at the address above, which prints no venue and no year. The [ICLR 2016 programme](https://iclr.cc/archive/www/doku.php%3Fid=iclr2016:main.html) lists a workshop-track poster of the same title by the same author, and that page is the source of the year and the venue here.

> [!notation]
> - $\mu_t$ — the first-moment decay rate at step $t$, which the source schedules; the schedule rises towards $\mu = 0.99$.
> - $\nu$ — the second-moment decay rate.
> - $\varepsilon$ — the constant that keeps the denominator away from zero.

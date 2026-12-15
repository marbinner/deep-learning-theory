---
type: paper
title: "Bootstrap your own latent: A new approach to self-supervised Learning"
authors: ["Jean-Bastien Grill", "Florian Strub", "Florent Altché", "Corentin Tallec", "Pierre H. Richemond", "Elena Buchatskaya", "Carl Doersch", "Bernardo Avila Pires", "Zhaohan Daniel Guo", "Mohammad Gheshlaghi Azar", "Bilal Piot", "Koray Kavukcuoglu", "Rémi Munos", "Michal Valko"]
year: 2020
venue: "Advances in Neural Information Processing Systems 33 (NeurIPS 2020)"
arxiv: "2006.07733"
summary: "Introduces BYOL: an online network predicts the representation of another view produced by an exponential-moving-average target network, reaching 74.3% top-1 on ImageNet linear evaluation without negative pairs."
review: draft
---

## What it shows

- BYOL trains an online network (encoder, projector, predictor) to predict the L2-normalized projection of a target network — the same architecture with weights an exponential moving average of the online weights, updated every step by the paper's `xi ← tau*xi + (1-tau)*theta` — with the target branch held by a stop-gradient and the loss symmetrized over the two views (Section 3.1, Equations 1–3).

> [!notation]
> - $\xi$ — the target network's weights in BYOL, the exponential moving average of the online weights $\theta$.
> - $\tau$ — the decay rate of the exponential moving average of the target network's weights.
- The paper's account of why BYOL does not collapse is a hypothesis, not a theorem: it hypothesizes that there is no joint loss whose gradient is BYOL's dynamics, and, assuming an optimal predictor, that the online updates follow in expectation the gradient of the expected conditional variance of the target projection given the online projection, so that discarding information from the online projection cannot decrease the loss (Section 3.2, Equation 5, Appendix H).
- A hard copy of the online weights into the target would propagate new sources of variability too; the source hypothesizes that the main role of the moving average is to keep the predictor near-optimal over training, and reports empirical support: removing the target network and raising the predictor's learning rate, or using a closed-form optimal linear predictor on the batch, avoids collapse (Section 3.2, Section 5, Appendix I).
- Ablations on ImageNet at 300 epochs: a target network updated instantaneously ($\tau=0$) gives 0.3% top-1, a constant random target ($\tau=1$) 18.8%, and every decay rate from 0.9 to 0.999 gives above 68.4% (Table 5(a)); removing the predictor collapses the representation, and the source reads this as an unsupervised version of Mean Teacher without the classification loss (Section 5, Table 5(b), "Relationship with Mean Teacher").
- The symmetrized loss of BYOL and the InfoNCE loss of SimCLR are recast in one formalism; the only variant that performs well without negative examples uses both a predictor and a moving-average target network, and adding a target network to SimCLR improves it by 1.6 points through a stabilization effect alone (Section 5, Table 5(b)).

## Limits

- The account of the mechanism is a hypothesis with empirical support: the paper writes "we hypothesize" for the instability of the collapsed equilibria and for the role of the moving average, and nothing in it is proved for the network that is trained.
- The conditional-variance reading of the update (Equation 5) assumes an optimal predictor and holds in expectation; Appendix H shows it is the gradient of the expected loss with the chain rule applied only through the predictor's input.
- All ablations are of one method on ImageNet under one linear-evaluation protocol, run over three seeds at 300 epochs; the paper does not measure what information the representation keeps as a function of the target's speed.
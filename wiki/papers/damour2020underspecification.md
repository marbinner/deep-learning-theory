---
type: paper
title: "Underspecification Presents Challenges for Credibility in Modern Machine Learning"
authors: [Alexander D'Amour, Katherine Heller, Dan Moldovan, Ben Adlam, Babak Alipanahi, Alex Beutel, Christina Chen, Jonathan Deaton, Jacob Eisenstein, Matthew D. Hoffman, Farhad Hormozdiari, Neil Houlsby, Shaobo Hou, Ghassen Jerfel, Alan Karthikesalingam, Mario Lucic, Yian Ma, Cory McLean, Diana Mincu, Akinori Mitani, Andrea Montanari, Zachary Nado, Vivek Natarajan, Christopher Nielson, Thomas F. Osborne, Rajiv Raman, Kim Ramasamy, Rory Sayres, Jessica Schrouff, Martin Seneviratne, Shannon Sequeira, Harini Suresh, Victor Veitch, Max Vladymyrov, Xuezhi Wang, Kellie Webster, Steve Yadlowsky, Taedong Yun, Xiaohua Zhai, D. Sculley]
year: 2022
venue: "Journal of Machine Learning Research 23(226):1-61"
arxiv: "2011.03395"
summary: "Names underspecification — many predictors with equivalent held-out training-domain performance — as a cause of divergent behaviour under distribution shift, shown by a random features analysis and seed-perturbed ensembles in five domains."
review: draft
---

## What it shows

- Defines underspecification: an ML pipeline is underspecified if many distinct predictors could be returned with similar predictive risk, and the difficulty arises when members of the risk-equivalent set encode substantially different inductive biases that separate under distribution change (Section 2.1).
- Shows in a random features model with min-norm interpolation that two independent random first layers give predictors with indistinguishable in-distribution risk that are nearly orthogonal, and that for each first layer there is a small adversarial mean shift that triples its risk while barely changing the risk of an independent one; in-distribution risk is asymptotically the same for almost every first layer (Section 3.2; Appendix E, Theorem 1 and Remark 1).
- Shows in three warm-ups — a simulated SIR epidemic model, the random features analysis, and linear polygenic risk scores on UK Biobank data — that arbitrary choices that leave training-domain fit fixed determine behaviour in a new domain (Sections 3.1–3.3).
- Reports an ensemble protocol — retrain a production pipeline perturbing only small parts of it (seed, initialization distribution, recurrent unit) — and finds in computer vision (50 ResNet-50 and 30 BiT runs), medical imaging (diabetic retinopathy and skin condition classifiers), NLP (five BERT large pretrainings and their fine-tunings) and electronic health records (15 RNN models for acute kidney injury prediction) that stress test performance varies across the ensemble well beyond iid performance variation, with weak rank correlation to it (Sections 4–8).

## Limits

- The case studies are empirical and the paper's protocol is a conservative indicator: it explores underspecification through small perturbations of the pipeline, and the authors say the methodology underestimates the impact of underspecification (Section 4; Section 9).
- The p-values of the permutation and F tests are interpreted by the authors as descriptive or exploratory statistics, not for inference (Sections 5.2, 6.2 and 7.1.3).
- The theory is for a random features model with min-norm least squares, uniform spherical inputs and weights, and a linear target, in proportional asymptotics (Appendix E); the exact sensitivity formula is derived in the limit of vanishing ridge penalty.
- The paper proposes stress testing and additional constraints as responses but tests no systematic mitigation; Appendix A gives one example where ensembling does not beat the best member, and Appendix C.3 one preliminary ablation (Sections 9).
- This note's characterisation of the paper's scope: it names and measures a failure mode across pipelines; it does not predict which predictor a pipeline returns, and its remedies are conjectured, not evaluated.
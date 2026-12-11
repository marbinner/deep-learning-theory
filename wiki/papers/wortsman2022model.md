---
type: paper
title: "Model soups: averaging weights of multiple fine-tuned models improves accuracy without increasing inference time"
authors: [Mitchell Wortsman, Gabriel Ilharco, Samir Yitzhak Gadre, Rebecca Roelofs, Raphael Gontijo-Lopes, Ari S. Morcos, Hongseok Namkoong, Ali Farhadi, Yair Carmon, Simon Kornblith, Ludwig Schmidt]
year: 2022
venue: "International Conference on Machine Learning (ICML 2022)"
arxiv: "2203.05482"
review: draft
summary: Shows that averaging the weights of several models fine-tuned from one initialization with different hyperparameters often beats the best single model at no extra inference cost, and relates soup and ensemble accuracy analytically.
---

## What it shows

- Introduces the **model soup**: instead of keeping the fine-tuned model with the best validation accuracy, average the weights of several models fine-tuned independently from the same initialization. The uniform soup averages all of them; the greedy soup adds models one by one, in decreasing validation accuracy, keeping one only if the average's validation accuracy does not fall (Section 2, Recipe 1).
- Reports that on ImageNet the greedy soup beats the best individual model of a hyperparameter sweep by 0.7 points for CLIP ViT-B/32 and 0.5 for ALIGN, and that the greedy soup over 58 ViT-G models fine-tuned on ImageNet, which selects 14 of them, reaches 90.94% top-1, a state of the art at the time, with no extra inference cost (Sections 3.3.1–3.3.2, Figures 1 and 5, Tables 1 and 4). Greedy soups also improve out-of-distribution accuracy and the accuracy on four GLUE text classification tasks for BERT and T5 (Table 5).
- Reports that the advantage of averaging two fine-tuned models correlates with the angle between their displacement vectors from the shared initialization: pairs whose updates are more orthogonal interpolate better (Section 3.2, Figure 3), and varying the learning rate, seed or data augmentation produces more orthogonal solutions.
- Derives an approximation, valid when the logits are not far from linear, for the difference between the loss of a two-model soup and of the logit ensemble of the same models: it is proportional to the negative second derivative of the loss along the interpolation path, plus a variance term of the logit difference that always favours the ensemble but is small when the models are similar or the soup predicts confidently (Section 4, Equation (1)); the approximation is empirically correlated with the true difference in the learning-rate regimes where soups work.
- Reports that uniform soups only help when all individual models are accurate, which high learning rates break; the greedy soup excludes such models (Section 3.3.1).

## Limits

The experiments fine-tune models pre-trained on large image-text or image datasets, and the paper says the improvements on an ImageNet-22k-pretrained model are less substantial (Section 5). Model soups do not improve calibration the way ensembles do (Section 5). The analytical comparison covers a soup of two models and is an approximation, not a bound; the paper states that more investigation is warranted for NLP (Section 3.3.3). The method averages models that share a pre-trained initialization; averaging independently trained models is not what it analyses.

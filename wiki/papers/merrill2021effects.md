---
type: paper
title: "Effects of Parameter Norm Growth During Transformer Training: Inductive Bias from Gradient Descent"
authors: [William Merrill, Vivek Ramanujan, Yoav Goldberg, Roy Schwartz, Noah A. Smith]
year: 2021
venue: "Proceedings of the 2021 Conference on Empirical Methods in Natural Language Processing (EMNLP 2021)"
arxiv: "2010.09697"
summary: "Documents that the parameter norm of transformers grows like the square root of the step count, proves that a diverging norm approaches a saturated network with step-function activations, and reads off its reduced capacity."
review: draft
---

## What it shows

- Empirically, the $\ell_2$ parameter norm of transformer language models, including T5 during its pretraining, grows proportionally to the square root of the timestep during training.
- Under assumptions stated in the paper, a transformer whose parameter norm diverges during training approaches a saturated network in which the nonlinearities act as step functions; saturated networks are known to have reduced capacity, describable with formal languages and automata.
- Internal representations of pretrained transformers approximate their saturated counterparts, while randomly initialized ones do not; two kinds of attention head emerge, one attending locally and one averaging globally.
- The paper proves that transformers are approximately homogeneous, which it offers as an explanation of the square-root growth.

## Limits

- The saturation result is a limit statement under assumptions the paper states; it is not a finite-time guarantee for a trained model.
- The square-root growth law is empirical, measured on the models the paper trains; the theory explains it only qualitatively for the approximately homogeneous class.
- The analysis says nothing about which function a saturated transformer learns on natural data.
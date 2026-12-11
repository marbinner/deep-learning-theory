---
type: paper
title: "In Search of Robust Measures of Generalization"
authors: [Gintare Karolina Dziugaite, Alexandre Drouin, Brady Neal, Nitarshan Rajkumar, Ethan Caballero, Linbo Wang, Ioannis Mitliagkas, Daniel M. Roy]
year: 2020
venue: "Advances in Neural Information Processing Systems 33 (NeurIPS 2020)"
arxiv: "2010.11924"
summary: Re-evaluates 24 generalization measures on CIFAR-10 and SVHN networks under a worst-case sign-error, and reports that every measure fails to predict the direction of a change in generalization in some environment.
review: draft
---

## What it shows

- Criticizes the averaging of rank correlations over hyperparameter axes in [[jiang2020fantastic]]: a theory of generalization is as strong as its weakest performance, so a measure should be evaluated by its worst sign-error over a family of environments, not by its average over them.
- Collects 10,000 runs from a grid of five hyperparameters on CIFAR-10 and SVHN, and evaluates 24 generalization measures on 1,600,000 paired comparisons in which the two networks differ in one hyperparameter. See [[No generalization measure is robust across every hyperparameter change]].
- Reports that for every one of the 24 measures there is at least one environment in which it always predicts the wrong direction, even though some measures are robust over 90% of environments. See [[No generalization measure is robust across every hyperparameter change]].
- Reports that most measures predict the effect of the training-set size, that width and depth changes are hard for all of them, and that norm-based measures do best when the learning rate changes. See [[Generalization measures survive some hyperparameter changes and not others]].
- Reports, in the single-network experiments it describes in its appendix, that many measures predict the numerical value of the gap better than a baseline that fits only a constant, under a robust mean squared error. See [[Generalization measures predict the numerical gap better than a constant]].
- Compares its sign-error with the average that [[jiang2020fantastic]] proposes, and states that the two are not directly comparable because the datasets are combined, the Monte Carlo noise is filtered, and the hyperparameter ranges differ.

## Limits

- The networks are convolutional Network-in-Network models without residual connections, at widths and depths the paper lists; it does not study transformers or residual networks.
- The study evaluates the measures as predictors under interventions on hyperparameters; the paper says it does not claim a causal relationship, and it does not intervene on the training trajectory.
- Its robust risk is a worst case over the finite family of environments the grid produces, not over all possible environments.
- The single-network experiments are reported in an appendix as robust mean squared errors of affine transformations of each measure; the paper does not report a table of individual values in the main text.
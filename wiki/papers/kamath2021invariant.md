---
type: paper
title: "Does Invariant Risk Minimization Capture Invariance?"
authors: [Pritish Kamath, Akilesh Tangella, Danica J. Sutherland, Nathan Srebro]
year: 2021
venue: "Proceedings of The 24th International Conference on Artificial Intelligence and Statistics (AISTATS), PMLR 130, pp. 4069-4077"
arxiv: "2101.01134"
summary: "Shows that the scalar variant of Invariant Risk Minimization can pick a predictor that does worse out of distribution than empirical risk minimization, and that invariances transfer only under conditions on the environment family."
review: draft
---

## What it shows

- Defines the set of invariant predictors for a chosen class of representations and classifiers, and shows that the scalar variant's feasible set can strictly contain the set of invariant predictors (Definition 3, Lemma 4, and Section 3, after Figure 2).
- On two-bit environments abstracting Colored MNIST, exhibits training environments on which the scalar variant provably selects a predictor that is not invariant and has a larger loss on a test environment where the spurious correlation is reversed than plain empirical risk minimization does, and shows that adding any number of further training environments with first parameter 0.1 and second parameter below 0.28 does not repair it (Section 3; Appendix B.1).
- Gives a family of environments on which the exact invariant-predictor selection of Invariant Risk Minimization picks, among the invariant predictors, one with a worse worst-case risk over all environments (Section 4, Proposition 6).
- Shows that invariances found on a set of training environments need not hold on all environments even for a continuous parameterization (Proposition 7), while for an analytic parameterization almost any two training environments recover exactly the invariant predictors of all of them (Proposition 8).
- Observes that on finite samples the exactly-invariant predictor set can be empty and the scalar variant then learns the trivial zero predictor (Section 6).

## Limits

- The failures are constructions and computations on small discrete or synthetic environments, with population losses or a fully connected network on Colored MNIST. On the original Colored MNIST environments of [[arjovsky2019invariant]] the practical objective still beat empirical risk minimization on the test environment (Section 3.1).
- The positive result of Proposition 8 needs an analytic parameterization of the set of environments and finite input and label spaces; the source leaves the case of a realistic set of environments open.
- The paper does not propose an algorithm; it asks for practical algorithms that approximate the exact invariant-predictor selection for a nonlinear class of classifiers.

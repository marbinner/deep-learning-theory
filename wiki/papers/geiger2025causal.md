---
type: paper
title: "Causal Abstraction: A Theoretical Foundation for Mechanistic Interpretability"
authors: ["Atticus Geiger", "Duligur Ibeling", "Amir Zur", "Maheep Chaudhary", "Sonakshi Chauhan", "Jing Huang", "Aryaman Arora", "Zhengxuan Wu", "Noah Goodman", "Christopher Potts", "Thomas Icard"]
year: 2025
venue: "Journal of Machine Learning Research 26(83):1-64"
arxiv: "2301.04709"
summary: A survey and extension of the theory of causal abstraction, generalizing it to arbitrary mechanism transformations and using it to define the core concepts and methods of mechanistic interpretability.
review: draft
---

## What it shows

The paper presents causal abstraction as a common language for mechanistic interpretability. It defines deterministic causal models with implicit graphical structure, hard and soft interventions, and the more general **interventionals**, which map old mechanisms to new ones. It isolates the classes of interventionals that form **intervention algebras**, and defines exact transformation, bijective translation, constructive abstraction, and approximate transformation for these classes. A constructive abstraction is given by an **alignment**: a partition of the low-level variables into one non-empty cell per high-level variable and a possibly empty cell of forgotten variables, together with a partial surjective map from each high-level cell to its variable. It holds when the induced translation commutes with every low-level intervention in the domain of the induced partial map from low-level to high-level interventions, namely those targeting full partition cells other than the forgotten cell.

The paper then defines interchange interventions, recursive interchange interventions, distributed interchange interventions, and **interchange intervention accuracy**, the proportion of aligned interventions on which the low-level and high-level models agree. It shows that these notions give precise definitions of polysemantic neurons, the linear representation hypothesis, modular features, and graded faithfulness, and it expresses activation patching, causal mediation analysis, causal scrubbing, circuit analysis, sparse autoencoders, distributed alignment search and steering in the same language.

## Limits

The theory is deterministic and has no probability, which the paper says is because it focuses on neural networks. Constructive abstraction and the other exact relations are all-or-nothing, so the paper introduces approximate transformation for practice, and the choice of the distance, the distribution over interventions and the statistic is left to the user. The paper is a synthesis; it does not report new experiments.

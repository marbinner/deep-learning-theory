---
type: result
title: "AtP* finds the important nodes of a language model at lower cost than attribution patching"
summary: On Pythia models from 410M to 12B, AtP* generally finds the most causally important nodes with fewer forward passes than attribution patching, though it pays an upfront cost and can be worse when it finds no new false negatives.
rigor: empirical
provenance: published
source: "[[kramar2024atp]]"
locator: "Abstract, Sections 3.1.1-3.1.2 and 4"
assumes: ["[[Clean and corrupted prompt pairs]]", "[[Causal language modeling on natural text]]", "[[Attribution patching with a query-key correction and gradient dropout (procedure)]]"]
unreported: [initialization]
architectures: ["[[Transformers]]"]
about: ["[[Automated circuit discovery]]"]
review: draft
---

The paper scores the nodes of a model's computational graph rather than its edges: for attention it takes the query, key, value and output of each head at each token position as separate nodes, and for MLPs each neuron. The true effect of a node is the change in the negative log probability of the correct token when the node's activation is patched, measured directly by activation patching, and a method is scored by the number of forward passes it needs to verify the nodes with the largest true effect. On [[Pythia]] models from 410M to 12B parameters, [[Attribution patching with a query-key correction and gradient dropout (procedure)|AtP*]] generally finds those nodes with fewer forward passes than attribution patching and than the alternative approximate methods, but it pays an upfront cost and can be worse than attribution patching when it finds no additional false negatives (Section 4.2); attribution patching alone also outperforms the alternatives. In the case the paper reports, Pythia-12B on the city prompt pair (CITY-PP), the query-key correction accounts for most of the reduction in false negatives among attention nodes, and GradDrop reduces the largest false negatives of MLP neurons, which the paper attributes to cancellation between the direct and the indirect effect of a node.

```quote
We investigate Attribution Patching (AtP) (Nanda, 2022), a fast gradient-based approximation to Activation Patching and find two classes of failure modes of AtP which lead to significant false negatives. [...] We present the first systematic study of AtP and alternative methods for faster activation patching and show that AtP significantly outperforms all other investigated methods, with AtP∗ providing further significant improvement.
```

## Method

The experiments use the Pythia suite from 410M to 12B parameters and the negative log probability of the clean prompt's target token as the metric. Two node granularities are compared: attention nodes, with the query, key, value and output of each head at each token position as separate nodes, and MLP neurons. The settings are three single prompt pairs — one for indirect object identification, one for factual recall of a country from a city, and one random pair from the Pile — and two prompt distributions, a reduced IOI distribution and a task that prompts for the indefinite article. The cost of a method is the number of forward passes, including the estimation and the verification of the top nodes one at a time, relative to an oracle that verifies the nodes in the order of their true effect. AtP* costs $L$ backward passes on top of the two forward passes and one backward pass of attribution patching, and the paper reports a diagnostic that uses subset sampling to bound the size of the false negatives that remain.

## Remarks

The statement is about nodes, not edges: it says which components carry a behaviour, and not which connections between them form a circuit. The paper's ground truth is activation patching with the absolute expected effect, which the paper notes can differ from the direct effect of a node. MLP neurons are not a semantically meaningful unit, and the paper says so. On prompt distributions the benefit of GradDrop is smaller than on single prompt pairs, and AtP* pays an upfront cost that AtP does not. The experiments do not include GPT-2 small or the hand-found circuits of the other statements on this page.
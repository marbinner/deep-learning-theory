---
type: result
summary: "In GPT-2 small, the 26-head circuit for indirect object identification reaches 87% of the model's mean logit difference, scored entirely on prompts from the paper's own generator of 15 templates."
rigor: empirical
provenance: published
source: "[[wang2023interpretability]]"
locator: "Section 4, Experimental validation; Section 2.1, Circuits and Knockouts; Appendix E"
assumes: ["[[Indirect object identification task]]", "[[IOI sentences from the paper's own templates]]"]
unreported: [initialization, algorithm, objective]
models: []
architectures: ["[[Transformers]]"]
quantity: ["[[Faithfulness of a circuit]]"]
about: ["[[Circuits and mechanistic interpretability]]"]
review: draft
---

In GPT-2 small, a decoder-only transformer with 12 layers and 12 heads per layer, the circuit of 26 attention heads that [[wang2023interpretability]] find for [[Indirect object identification task|indirect object identification]] reaches 87% of the whole model's performance: with every node outside the circuit knocked out by mean ablation, the circuit's average logit difference falls short of the model's by 0.46, 13% of the model's 3.56 — the faithfulness gap $|F(M)-F(C)|$, with $F$ the average logit difference over the task's prompts. The score is measured on the task's own prompts. The sentences come from the paper's generator of 15 templates with random single-token names, places and items, the counterfactual distribution that supplies the activations for the mean ablation keeps the grammatical structure of those templates and replaces the names with three unrelated random names, and the mean of each knocked-out node is taken across samples of the same template. The paper does not report the score of the whole circuit on any prompt outside this generator; it validates the previous-token, induction and duplicate-token heads of the circuit on sequences of random tokens (Appendices H and I), but never the circuit as a whole.

> [!notation]
> - $F$ — the average logit difference of a circuit over the task's prompts; the source writes it $F(C)$ for a circuit $C$.
> - $M$ — the whole model, the circuit with every node in it.
> - $C$ — a circuit: a set of nodes of the model's computation graph.

```quote
We create dataset samples for IOI using 15 templates (see Appendix E) with random single-token names, places and items. [...] In this work, all knockouts are performed in a modified $\mathsf{p}_{\mathrm{IOI}}$ distribution called $\mathsf{p}_{\mathrm{ABC}}$. It relies on the same generation procedure, but instead of using two names (IO and S) it used three unrelated random names (A, B and C). [...] To ensure that grammatical information is constant when averaging, we compute the mean of a node across samples of the same template. [...] For the circuit $C$ from Figure 2, we find that $|F(M)-F(C)|=0.46$, or only $13\%$ of $F(M)=3.56$. In other words, $C$ achieves $87\%$ of the performance of $M$.
```

## Method

The task is the one of the paper: sentences with an initial dependent clause naming an indirect object and a subject, a main clause that refers to the subject a second time and gives something to the indirect object, and the prediction of the name of the indirect object. The generator draws each name from a list of 100 English first names and each place and object from a hand-made list of 20 common words, every word one token long. The function of a circuit is defined by mean ablation over the counterfactual distribution, and the mean of a node is taken across samples of the same template so that grammatical information constant within a template is preserved. The mean logit difference is averaged over the task's prompts; the paper reports the whole model at 3.56, with the indirect object predicted over the subject 99.3% of the time.

## Remarks

The 87% is a score on the prompts the circuit was found on and scored with, and the paper does not measure the circuit on a template or a family of templates it did not generate. The adversarial examples of its Section 4.4 are built from a modification of the same templates, with an extra occurrence of the indirect object added as a natural sentence, and they lower the mean logit difference from 3.55 to 1.23; the paper cautions that the examples "are simple enough that they could have been found without our circuit with enough effort", and that "we do not have a full understanding of the mechanisms at play in these adversarial examples". The paper reports no test of the circuit on held-out prompts from the task, and its completeness test is a test of knockouts of the circuit's own nodes, not of a change of prompts.
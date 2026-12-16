---
type: result
summary: With random labels in the demonstrations on 16 classification datasets, accuracy stays flat across GPT-3, LLaMA and OPT model sizes and demonstration counts, remaining above the random baseline even for 350M models.
rigor: empirical
provenance: published
source: "[[pan2023what]]"
locator: "Section 4.1 and Figure 2"
about: ["[[Learning a task or recognizing one]]", "[[In-context learning]]"]
shows: ["[[Task recognition]]"]
assumes: ["[[Causal language modeling on natural text]]", "[[Sixteen natural-language classification datasets with controlled label mappings]]"]
unreported: [initialization, algorithm]
architectures: ["[[Transformers]]"]
review: draft
---

Across the GPT-3, LLaMA and OPT families, from 350 million to 175 billion parameters, on 16 natural-language classification datasets, the Random setting pairs inputs with labels drawn uniformly at random from the label space while keeping the natural-language prompt. Its accuracy does not increase with model size or with the number of demonstrations, up to 32, and remains roughly flat for all model families. It is significantly above the random baseline even with small models and few examples: the smallest 350M parameter models recognize the task with 8 examples, with about 10 points of average lead over the random baseline for GPT-3 ada and 5 points for OPT-350M. The paper concludes that task recognition is a broader capability that does not drastically scale with model size or number of demonstrations.

```quote
Overall, the Random curves do not increase with either model sizes or number of demonstrations, remaining largely flat;
considering the scenario with small model sizes and few examples ($K=8$),
there is an insignificant gap between Random and Gold.
[...]
For all model families,
the Random setting shows similar performance at all sizes and numbers of demonstrations.
Moreover, TR performance is significantly stronger than the random baseline, even with small models and few examples. For instance, even the smallest 350M parameter models are able to recognize the task using just $8$ examples, drawing around $10$ points of average performance lead against the random baseline for GPT-3 ada and $5$ points for OPT-350M.
This shows that task recognition from in-context examples does not drastically scale with model sizes or numbers of examples.
```

## Method

Empirical. [[pan2023what]] evaluate on 16 classification datasets across sentiment analysis, toxicity detection, natural-language inference or paraphrase detection, and topic or stance classification, using GPT-3 ada to davinci, OPT from 350M to 66B and LLaMA from 7B to 65B (Sections 3.1 and 3.2). Random labels are sampled uniformly from the label space with the same natural prompts as Gold; accuracy is averaged over datasets and three manually designed prompt templates (Sections 2 and 3.3). Figure 2 reports average accuracy with variance across three prompts; GPT-3 is evaluated on 150 examples per dataset and OPT and LLaMA on 1,350 (Section 3.3).

## Remarks

- The Random setting removes the ground-truth input-label pairings but keeps the natural-language inputs and the label set, so the model can still recognize the task from the input distribution and the label semantics. This is the operational test of [[Task recognition]].
- The paper notes that the OPT curves show significant variance, which it attributes to possible undertraining (Section 4.1).
- The setting is limited to classification tasks; the paper leaves other task types for future work (Limitations).

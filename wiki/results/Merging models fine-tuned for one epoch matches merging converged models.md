---
type: result
summary: Merging task vectors of models fine-tuned for one epoch often performs comparably to merging models fine-tuned to convergence across the seven vision benchmarks; the first epoch carries the largest share of the gradient norm.
rigor: empirical
provenance: published
source: "[[zhou2025vectors]]"
locator: "Section 2.1, Figures 2 and 3"
assumes: ["[[Full-batch gradient descent on empirical task losses]]"]
about: ["[[Task arithmetic and model merging]]"]
uses: ["[[Task vector]]", "[[Task arithmetic (definition)]]"]
models: []
architectures: []
unreported: [data, target, initialization, objective, architecture]
review: draft
---

Fine-tune one model per task from the same pretrained initialization and merge them by [[Task arithmetic (definition)|adding]] their [[Task vector|task vectors]], with the models fine-tuned either to convergence or for a single epoch. The two merges often perform comparably across the seven vision benchmarks of the source, and the first epoch of fine-tuning carries the largest share of the total gradient norm, with the gradients of the first five epochs keeping a cosine similarity above 0.8 with the first epoch's: the first-epoch task vectors are the ones closest to the true task-loss gradients of [[A one-epoch task vector equals a scaled negative gradient]].

```quote
We compared the performance of TA obtained by merging models either at full convergence or after just one epoch of finetuning per task (Fig. 2). Remarkably, the multitask model obtained by merging models finetuned for a single epoch performs competitively to the one obtained by merging models finetuned to convergence across all tasks. [...] We observe that the first epoch contributes the largest share of total gradient norms across training. [...] As depicted in Fig. 3(b), the gradients from the first $5$ epochs maintain a high cosine similarity ($>0.8$) with the first epoch's gradient.
```

## Remarks

- The benchmarks are the seven vision datasets of the source (including RESISC45 and DTD, where the dominance of the first epoch is less pronounced); the source does not report a text experiment for this claim.
- The claim that the first epoch dominates rests on Figures 2 and 3 of the source; the source's theory covers full-batch gradient descent, and it says its analysis does not apply exactly to stochastic or adaptive optimizers.
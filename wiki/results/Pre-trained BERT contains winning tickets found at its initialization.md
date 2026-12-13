---
type: result
summary: In BERT-base on GLUE and SQuAD tasks, iterative magnitude pruning finds subnetworks at 40% to 90% sparsity that match the full model from the pre-trained initialization, while random pruning or reinitialization of the mask falls far below.
rigor: empirical
provenance: published
source: "[[chen2020lottery]]"
locator: "Sections 3, 4 and 5"
assumes: ["[[Iterative magnitude pruning]]", "[[Pretrained language model initialization]]", "[[English sentence classification and extractive question answering tasks]]"]
uses: ["[[GLUE]]", "[[SQuAD]]", "[[BERT]]"]
unreported: [target, objective, regime]
architectures: ["[[Transformers]]"]
about: ["[[Lottery ticket hypothesis]]"]
review: draft
---

In BERT-base, a twelve-block transformer encoder of 110 million parameters pre-trained by masked language modeling, [[Iterative magnitude pruning|iterative magnitude pruning]] on a downstream task finds a [[Winning ticket|winning ticket]] at a sparsity between 40% and 90% for every task tested, the masked language modeling task and the nine tasks of [[GLUE]] and SQuAD: the subnetwork, its kept weights set to the pre-trained values and its task-specific layer trained, reaches a performance within one standard deviation of the full model, from 82.6% on MNLI at 70% sparsity to 91.9% on SST-2 at 60%. The specific mask and the pre-trained initialization are both needed: a random pruning mask of the same size or a random reinitialization of the kept weights falls below the ticket by 15 to 21 percentage points on MNLI at its highest ticket sparsity, and shuffling the pre-trained weights within each layer falls short too. Rewinding to a step during fine-tuning does not notably improve performance. The subnetwork found on the masked language modeling task is universal in the sense that its transfer performance matches same-task performance in all cases, while the transfer of the subnetworks found on downstream tasks is the exception: of the eleven tasks the paper considers, subnetworks from only three source tasks transfer to more than two other tasks.

```quote
We indeed find winning tickets for the MLM task and all downstream tasks
(Table 2).
To account for fluctuations in performance, we consider a subnetwork to be a winning ticket if the performance of full BERT is within one standard deviation of the performance of the subnetwork.
```

## Method

- The source runs [[Iterative magnitude pruning]] on each task from the pre-trained weights $\theta_0$, rewinding the survivors to $\theta_0$ at every round, and trains the resulting subnetwork with the task-specific classification layer, added for the task and less than 3% of the parameters, by AdamW with a linearly decaying learning rate (Tables 1 and 2; Sections 3 and 4). A subnetwork counts as a winning ticket when the performance of the full model is within one standard deviation of its own; Table 2 reports five runs per entry at each task's highest ticket sparsity. The training loss of the tasks is the task's own standard loss, which the paper does not name, so `objective` is left out; the experiments are at the sizes the paper runs them at, so `regime` is left out; the paper does not say what the target of each dataset is — the tasks are scored by accuracy, by matched accuracy for MNLI, by Pearson correlation for STS-B and by Matthews correlation for CoLA (Table 1) — so `target` is left out too.
- The transfer experiments prune to a fixed 70% sparsity, train the subnetwork found on a source task on each target task with a new randomly initialized classification layer, and compare with the same-task performance, each number averaged over three runs (Section 5, Figures 2 and 3).
- The source's symbol for the mask is `m`; the wiki writes it $\mu$, as in [[Winning ticket]]. The pre-trained weights are written $\theta_0$ in the paper and here too, since $\theta_0$ is the wiki's symbol for the parameters at initialization.

## Remarks

- The note bears on [[Every dense network contains a winning ticket]] only by analogy: the conjecture is about a dense network with parameters drawn at random from an initialization distribution, and the initialization here is the outcome of a pre-training run on the masked language modeling task, 1M steps of it, so the setting lies outside what the conjecture says. What it measures is whether the observations of the original paper extend to a transformer with a pre-trained initialization, and the source answers that they do: "We conclude that the lottery ticket observations from other computer vision and NLP settings extend to BERT models with a pre-trained initialization. In fact, the biggest caveat of prior work—that, in larger-scale settings, matching subnetworks can only be found early in training—disappears" (Section 1).
- The winning criterion is looser than the conjecture's: within one standard deviation of the full model, not an exact match, and the source does not test the subnetwork's speed to minimum validation loss against the dense network's.
- The note does not measure what happens between the pre-trained initialization and the subnetwork along fine-tuning of the dense network itself; [[Rewinding to early training finds matching subnetworks at ImageNet scale]] measures the same departure from initialization in vision networks, and this note measures the case in which rewinding is not needed.
- The universality of the masked-language-modeling subnetwork is a property of that task's mask, not of every mask: the source reports that downstream-task subnetworks transfer only in a limited fashion (Section 5).

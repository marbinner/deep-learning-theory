---
type: open-problem
summary: "How many prompts are needed to certify that a circuit found on one set of templates explains behavior on a new family of templates?"
home: "[[Open problems]]"
prerequisites: ["[[Circuits and mechanistic interpretability]]", "[[Activation patching]]"]
status: open
review: draft
---

> [!open]
> For a circuit found on a set of templates of one task, how many prompts of a second, different family of templates of the same task are needed to certify — with a stated confidence — that the circuit explains the model's behaviour on that second family?

## The question

No paper states this question, and no source states a conjecture that answers it, so this page states none. The question is the hub's: it asks how many prompts of a new family of templates certify that a circuit found on one family explains behaviour on the new family. What the sources give are measurements of a circuit's score on the prompts it was found on, one measurement on held-out pairs of the same dataset, and one cross-task transfer that fails; none of them turns a number of prompts into a certificate. As this page reads it, a precise statement would have to fix five things.

- **The circuit.** A circuit is a set of nodes of the model's computational graph, and the sources find them in different ways — by hand, by path patching ([[wang2023interpretability]]), by automated search on prompt pairs ([[conmy2023towards]]; [[hanna2024faithfulness]]), by attribution on autoencoder features ([[marks2024sparse]]). A statement would say whether the certificate is for the circuit as found or for any circuit of the same faithfulness on the first family; the sources show that many circuits can reach a given faithfulness ([[hanna2024faithfulness]]).
- **The families.** "A new family of templates" is not defined by any source. The families that occur in the cited work are the 15 templates of the IOI generator ([[wang2023interpretability]]), the four variants of the subject-verb agreement task ([[marks2024sparse]]), and the pairs of simple tasks of [[hanna2024faithfulness]]; a new family could mean a different template within the same generator, a different variant of the task, or a different task. A statement would fix what counts as one family and how far a new family may be from the first.
- **The metric.** Every source measures with a task metric — a mean logit difference, a probability difference, a Kullback-Leibler divergence — and none of them measures the change of the model's behaviour on the new family directly. A certificate would have to say which quantity it bounds on the new family, and at what threshold a circuit counts as explaining the behaviour.
- **The confidence.** No source attaches a confidence to a score. A certificate would have to say under which distribution over prompts the number of prompts is a bound — the prompts of the new family drawn independently, or the whole family taken as one object — and at what level.
- **The intervention.** The faithfulness of a circuit is defined by an intervention: replacing the activations of the edges outside the circuit by their activations on corrupted inputs ([[hanna2024faithfulness]]), or mean-ablating the nodes outside the circuit ([[wang2023interpretability]]; [[marks2024sparse]]). In every source the circuit is found and scored on the same prompt pairs — the condition [[Circuit scored on the prompts it was found on]] — so the score says nothing about a family the circuit was not found on. The sources show that the intervention itself changes what is found — the corruption method changes the layers at which activation patching localizes a behaviour ([[The corruption method changes the layers at which activation patching localizes factual recall]]), and Gaussian noising puts the model's internals off their distribution ([[Which token is corrupted changes which attention heads activation patching finds]]). A certificate would have to fix the intervention, not only the prompts.

## What is known

The partial results are scores of circuits on the prompts they were found on, one held-out measurement on pairs of the same dataset, and cross-task transfers that fail at moderate overlap. The page gets a table of them by setting from their `models` and `architectures`.

### The scores are of the prompts the circuit was found on

The hand-found IOI circuit of [[wang2023interpretability]] reaches 87% of the model's mean logit difference, and every prompt of that score — the task sentences and the counterfactual sentences that supply the mean ablation — comes from the paper's own generator of 15 templates:

![[An IOI circuit found by hand reaches 87 percent of the model's performance on the task's templates]]

The paper does not measure the whole circuit on any prompt outside its generator, although Appendices H and I validate several of its heads — the previous-token, induction and duplicate-token heads — on sequences of random tokens. Its completeness test is a test of knockouts of the circuit's own nodes, not of a change of prompts, and its adversarial examples are built from a modification of the same templates: they lower the mean logit difference from 3.55 to 1.23, and the paper cautions that the examples are simple enough to have been found without the circuit.

The automated methods are scored the same way. [[conmy2023towards]] run their IOI experiments on a dataset of 50 text examples from one template of the IOI generator, and they score the recovered IOI circuit against the hand-found circuit by ROC curves; their mainline evaluation of the recovered circuits is the KL divergence on a held-out test set of the induction task, not of IOI. [[hanna2024faithfulness]] generate 1000 IOI sentences with the same generator and score every circuit they find on those sentences. In none of these is a circuit scored on prompts of a family it was not found on.

### One held-out measurement, on pairs of the same dataset

The one source that scores a circuit on prompts it was not found on is [[marks2024sparse]]: its sparse feature circuits for subject-verb agreement keep their faithfulness on a test split of contrastive pairs not used to discover them:

![[Feature circuits on subject-verb agreement keep their faithfulness on held-out contrastive pairs]]

The held-out pairs are pairs of the same task with the same generator as the train pairs — the word "held-out" names a test split of one dataset, not a new family of templates — and the paper drops the first third of the circuit from the evaluation, because the train and test splits share no tokens. As this page reads it, this is the closest measurement to the question, and it does not answer it: no number of prompts is attached to the score, and no family beyond the generator is tried.

### Cross-task transfer fails at moderate overlap

[[hanna2024faithfulness]] test whether the circuit of one task explains another task's behaviour, and they find that overlap between the circuits does not predict the faithfulness of the transfer:

![[Circuit overlap does not measure faithfulness]]

The Hypernymy and Capital-Country circuits have a node overlap of 0.58, and the Hypernymy circuit reaches a faithfulness of 0.61 on the Capital-Country task while the Capital-Country circuit reaches 0.2 on the Hypernymy task: for one value of overlap, two very different values of faithfulness. The transfer is asymmetric — a larger circuit can be faithful on several tasks, a smaller one on none — and the paper concludes that overlap is not a good predictor of cross-task faithfulness at moderate overlap. The tasks are different tasks, not different template families of one task, so this is evidence about the limits of transfer, not a measurement of it.

### What the intervention contributes

As this page reads it, the scores above are scores of an intervention as much as of a circuit. On IOI in GPT-2 small, corrupting the second occurrence of the subject misses at least two of the three name-mover heads under every method and metric, while corrupting the first occurrence and the indirect object finds all three in most cases:

![[Which token is corrupted changes which attention heads activation patching finds]]

On factual recall in GPT-2 XL, Gaussian noising of the subject token gives a clear peak at early-middle layers that symmetric token replacement does not, and across window sizes the peak under noising is 2 to 5 times higher:

![[The corruption method changes the layers at which activation patching localizes factual recall]]

Both results say that the localization moves with the corruption and with the token corrupted; as this page reads it, the prompts and the corruption are part of what the circuit explains, and neither paper says how many prompts of a new family would be needed to see past that.

## What a solution would have to show

A solution would state, for a fixed model, a fixed circuit and a fixed metric, a number $n$ of prompts of a new family of templates with the following property: if the circuit's faithfulness on $n$ prompts of the new family, drawn independently, is above a stated threshold, then with a stated confidence the circuit explains the model's behaviour on the whole family. The statement would have to fix the five parts of the question above — the circuit, the families, the metric, the confidence and the intervention — and it would have to say what the answer depends on: the distance between the two families, the size of the circuit, the metric, the intervention.

The results above leave out three things such a statement would have to address. First, no source reports a faithfulness of a circuit on a family of templates it was not found on, except the held-out pairs of [[marks2024sparse]], which are pairs of the same generator; a statement would need at least one measurement of that kind, on two or more families, to fix the distance between the families that the statement speaks of. Second, no source attaches a confidence to a score, and the sources that vary the prompts — the corruption methods of [[zhang2024best]], the template variants of [[wang2023interpretability]] — show that the score moves with the prompts; as this page reads it, a bound without a confidence would not be a certificate. Third, the cross-task result of [[hanna2024faithfulness]] shows that a circuit faithful on one task can be unfaithful on another at moderate overlap; as this page reads it, a statement about template families of one task would have to say why the transfer is easier there, or would have to fail for the same reason.

## Approaches tried

- **Scoring the circuit on the prompts it was found on** ([[wang2023interpretability]], Section 4). The hand-found IOI circuit is validated by faithfulness, completeness and minimality, all measured on the task's own templates: mean ablation over the counterfactual distribution for the faithfulness, greedy and random knockouts of the circuit's own nodes for the completeness. It went as far as the 87% faithfulness and the incompleteness of up to 87% of the logit difference under greedy knockouts, and stopped at the generator's edge: the paper reports no test on a template or a family of templates it did not generate. Its adversarial examples — a natural sentence that duplicates both the subject and the indirect object, added to a template sentence — lower the mean logit difference from 3.55 to 1.23, and the paper says the pattern behind them is beyond the analysis of its Section 3; the paper also validates several of its heads on sequences of random tokens, outside the task's prompts (Appendices H and I).
- **Held-out pairs of the same dataset** ([[marks2024sparse]], Section 3.2). The sparse feature circuits for subject-verb agreement are scored on a test split of contrastive pairs not used to discover them, and small feature circuits explain most of the model's behaviour there. It went as far as a faithfulness score on held-out pairs of the same generator, and stopped there: the paper does not vary the family of templates, does not attach a confidence to the score, and drops the first third of the circuit because the splits share no tokens. As this page reads it, that is where the measured evidence stops for the question here.
- **Cross-task transfer** ([[hanna2024faithfulness]], Section 5). The circuits of six tasks are run on each other's tasks, and the overlap of the circuits is compared with the faithfulness of the transfer. It went as far as the finding that at moderate overlap the transfer is not predictable from the overlap — 0.58 overlap giving 0.61 faithfulness one way and 0.2 the other — and stopped at the task level: the tasks are different tasks, and the paper does not measure template families within one task.
- **Varying the intervention** ([[zhang2024best]], Sections 3 and 4). The corruption method and the corrupted token of activation patching are varied on IOI and factual recall, and the localization moves with them: the layers at which the effect peaks change with the corruption, and the heads found change with the corrupted token. It went as far as showing that the prompts and the corruption are part of what a circuit explains, and stopped at the observation; no source turns the variation into a bound on the number of prompts.
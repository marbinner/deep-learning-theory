---
type: open-problem
summary: "Which changes to a task distinguish learning a new rule from selecting a familiar rule that agrees on all demonstrations?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> For a model shown demonstrations of a task, which changes to the task, the pretraining distribution, or the prompt decide whether it selects a familiar task that agrees with the demonstrations or learns the new input-label mapping the demonstrations show?

## The question

No paper states this question as a conjecture, so the page states it in words. [[pan2023what]] separate the two ways a model can use in-context demonstrations, and the distinction they draw is the one this question asks about: a model that recognizes a task from the input distribution and the label set uses its pretraining prior, while a model that learns the task uses the input-label pairings to acquire a mapping it may never have seen. The two properties are the following.

![[Task recognition]]

![[Task learning]]

The question is what changes make a model cross between them. For a stated class of models and a distribution over tasks, which changes to the labels in the demonstrations, the number of demonstrations, the model scale, the diversity of the pretraining tasks, or the pretraining data move a model from [[Task recognition]] to [[Task learning]], and which do not? [[pan2023what]] state the behavioral distinction, limit their experiments to classification, and do not identify a mechanism (Limitations); [[raventos2023pretraining]] state a task-diversity threshold for linear regression with a finite set of Gaussian tasks (Section 3.1); and [[lin2024dual]] describe the transition between task retrieval and task learning in their Gaussian-mixture model of linear regression (Section 4.5). The two open questions nearest to this one are [[In-context learning in pretrained language models]], about the mechanisms at work, and [[In-context versus in-weights learning]], about where knowledge lives.

## What is known

The label-space manipulation of [[pan2023what]] gives an operational separation on natural-language classification tasks. A Random setting keeps the natural-language inputs and label set but breaks the input-label pairings, testing whether the model can recognize the task without the mapping; an Abstract setting replaces the labels with abstract characters under minimal prompts, so the model can only solve the task by reading the pairings. On 16 classification datasets across GPT-3, LLaMA and OPT, task recognition is already present in small models and stays flat with scale and number of demonstrations, while task learning emerges with model scale and improves with more demonstrations.

![[Task recognition from random-label demonstrations appears at all model scales]]

![[Task learning of new label mappings emerges with model scale and more demonstrations]]

The few-shot probes of [[min2022rethinking]] and [[wei2023larger]] point to the same change in what the demonstrations contribute. For models up to the size of davinci, replacing gold labels with random labels costs little in few-shot prompts, while models larger than those tested there follow flipped or semantically unrelated labels, so the pairings become necessary only at larger scale. [[agarwal2024manyshot]] carry the question to many-shot prompts: with an LLM and a larger context, rotated or abstract labels on sentiment classification first perform far below default labels and then improve with the number of demonstrations until they approach the default-label accuracy.

![[Random labels in demonstrations barely reduce in-context performance]]

![[Overriding semantic priors with in-context labels emerges with model scale]]

![[Learning semantically unrelated input-label mappings in context emerges with model scale]]

![[Many-shot in-context learning overrides pretraining biases]]

The many-shot regime also shows that the pairings can hurt. [[lin2024dual]] extend the random-label experiment of [[min2022rethinking]] beyond 32 demonstrations on its five classification datasets, using models with longer context windows, and report that the error rate with random labels rises at large numbers of examples while the error rate with true labels does not. In the same paper they model pretraining tasks as a Gaussian mixture of noisy linear regression problems: the posterior over tasks updates both the mixture weights and the component centres, which they call component re-weighting and component shifting. With few in-context examples, under some mild assumptions and with low task noise, re-weighting dominates, giving task retrieval from pretraining priors; with many examples shifting dominates, giving task learning; and under biased labels the risk is bounded above and starts increasing at large numbers of examples.

![[Random labels in many-shot demonstrations raise error again after an initial improvement]]

In synthetic linear regression, changing the task diversity moves the transformer from the Bayes estimator for the finite pretraining distribution towards ridge regression, with the crossover sharpening into a threshold as the number of sequences per task grows. [[raventos2023pretraining]] pretrain a transformer on noisy linear regression examples whose task vector is drawn uniformly from a finite set of tasks. At low task diversity the transformer matches the discrete Bayes estimator optimal for the finite pretraining distribution and underperforms ridge on new tasks, while above a task-diversity threshold it departs from that estimator and approaches ridge on both pretraining and new tasks. Changing the number of pretraining tasks therefore moves the model from behaving like the Bayesian estimator with the finite pretraining task prior to learning new tasks in context, with the threshold increasing with task dimension and lowered by weight decay.

![[A task-diversity threshold separates retrieval of pretraining regression tasks from learning new ones]]

Two further approaches measure the separation during pretraining and inside the model. [[wang2024investigating]] follow the Random and Abstract settings across pretraining checkpoints of language models and report that task recognition and task learning often move in opposite directions between consecutive checkpoints, with larger model size moving that competition earlier and lowering its average intensity (with the exception of Pythia-1B), larger dataset size postponing it, and data curricula changing when it is active. [[yang2025localizing]] score attention heads for the two components in eight-shot classification prompts and find that ablating top task-recognition heads mainly collapses the prediction of labels within the demonstrated label set, while ablating top task-learning heads mainly lowers accuracy; shuffling demonstration text disables the effect of the latter, and replacing the labels with arbitrary tokens disables the effect of the former.

![[Task recognition and task learning change in opposite directions during pretraining]]

![[Task-recognition and task-learning attention heads are separable by ablation and perturbation]]

[[pan2023what]] and [[wei2023larger]] measure accuracy on natural-language classification, [[raventos2023pretraining]] measures distance to optimal linear regression estimators, [[lin2024dual]] analyzes a Gaussian-mixture model of noisy linear regression tasks and measures classification error with random labels in LLMs, [[wang2024investigating]] correlates checkpoint-to-checkpoint changes, and [[yang2025localizing]] measures attention-head ablations on classification prompts. [[pan2023what]] state that their experiments are limited to classification tasks and that how models learn mechanistically is elusive (Limitations); [[raventos2023pretraining]] ask how the observations carry over to language and how to measure task diversity in natural corpora (Section 5); [[lin2024dual]] names the gap between its linear regression tasks and complex nonlinear categorical tasks of language models as a limitation (Section 7); and [[wang2024investigating]] states that its study is on classification and models up to 12 billion parameters (Section 7).

## What a solution would have to show

For a named class of models and task distributions spanning the natural-language settings of [[pan2023what]] and the regression setting of [[raventos2023pretraining]], the page asks for one of two kinds of answer.

1. **A criterion for the crossover.** Which changes to the task or prompt are sufficient, and which necessary, to move a model from selecting a familiar task to learning the new mapping? [[pan2023what]] state that their experiments are limited to classification and leave open whether a model that follows a new mapping maps it back to pretraining concepts (Limitations); [[lin2024dual]] report that the error rate with random labels rises at large numbers of examples (Section 6.3); and [[agarwal2024manyshot]] report that accuracy with rotated or abstract labels improves with the number of demonstrations (Section 4.1).
2. **A proof or a controlled measurement.** How does the threshold or transition depend on the task distribution and the model beyond the uniform finite Gaussian tasks of [[raventos2023pretraining]] and the linear Gaussian mixture of [[lin2024dual]]? [[raventos2023pretraining]] ask how its observations carry over to language and how to measure task diversity in natural corpora (Section 5); [[lin2024dual]] names the gap between linear regression tasks and complex nonlinear categorical tasks of language models as a limitation (Section 7); [[yang2025localizing]] identifies task-recognition and task-learning heads and reports that they can be controlled separately (Section 4.2); and [[wang2024investigating]] measures checkpoint-to-checkpoint competition during pretraining (Section 3.2).

[[raventos2023pretraining]] and [[lin2024dual]] analyze linear regression models rather than language models; [[pan2023what]], [[min2022rethinking]], [[wei2023larger]], [[agarwal2024manyshot]] and [[lin2024dual]] measure classification behavior; [[wang2024investigating]] measures pretraining dynamics; and [[yang2025localizing]] localizes the two components in classification prompts. [[pan2023what]] define task learning by the use of the input-label pairings (Section 2), while [[raventos2023pretraining]] evaluate learning on tasks not drawn from the finite pretraining distribution (Section 2).

## Approaches tried

- **Label-space manipulation in language models** ([[pan2023what]], [[min2022rethinking]], [[wei2023larger]], [[agarwal2024manyshot]], [[lin2024dual]]): separate recognition from learning by breaking or remapping the labels of the demonstrations, and vary model scale and the number of examples. [[pan2023what]] use the Gold, Random and Abstract settings on 16 classification datasets and state that their experiments are limited to classification and that the mechanism of learning is elusive (Limitations); [[min2022rethinking]] replace gold labels with random labels in few-shot prompts; [[wei2023larger]] use flipped and semantically unrelated labels; [[agarwal2024manyshot]] use rotated and abstract labels on sentiment analysis with many shots; and [[lin2024dual]] use random labels on five classification datasets with long contexts. [[lin2024dual]] states that its theoretical model assumes linear regression tasks and noiseless in-context labels (Section 7).
- **Synthetic regression with controlled task distributions** ([[raventos2023pretraining]], [[lin2024dual]]): [[raventos2023pretraining]] chooses the pretraining task distribution so that the optimal estimators are known and compares the transformer with them; [[lin2024dual]] derives the closed-form posterior and prediction of the Bayes-optimal predictor and relates retrieval and learning to component re-weighting and shifting. [[raventos2023pretraining]] obtains a task-diversity threshold and [[lin2024dual]] argues under some mild assumptions that re-weighting dominates with few examples and shifting with many; their theoretical accounts assume linear Gaussian regression tasks, and the carry-over to natural-language pretraining is left open (Section 5 of [[raventos2023pretraining]]; Section 7 of [[lin2024dual]]).
- **Pretraining dynamics** ([[wang2024investigating]]): follow the Random and Abstract accuracies across intermediate checkpoints of language models and measure when they move in opposite directions. It finds competition throughout pretraining and a negative correlation with final in-context performance, and the paper states that its study is on classification tasks and models up to 12 billion parameters (Section 7).
- **Mechanistic localization** ([[yang2025localizing]]): score and ablate attention heads for task recognition and task learning, and perturb the demonstrations to test their independence. It separates the two components causally in classification prompts and finds that they can be controlled separately, and it also steers task-recognition and task-learning heads in a review-generation task and on SubjQA (Section 4.3).
- **Probabilistic accounts of the two modes** ([[lin2024dual]], [[raventos2023pretraining]]): derive the optimal predictor under a prior over tasks and relate retrieval and learning to posterior re-weighting and shifting, or to the finite pretraining task distribution and the ridge estimator. These accounts explain the two modes in their models; the Gaussian-mixture account of [[lin2024dual]] predicts bounded efficacy with biased labels. The assumptions are linear and Gaussian, and how to choose or measure an analogous task diversity for natural-language pretraining remains open.

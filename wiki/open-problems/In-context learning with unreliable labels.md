---
type: open-problem
summary: "How much overlap among several noisy demonstrators lets an in-context model infer their relative reliability without seeing any trusted labels?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> When a prompt contains labels from several demonstrators of unknown reliability, some of them labelling the same inputs, how much overlap among those demonstrations is needed for an in-context model to infer which demonstrators are more reliable, without any trusted labels?

## The question

No paper among [[cheng2024exploring]], [[frei2024trained]], [[kang2024incontext]], [[dutta2024annotator]], [[gao2024noise]] and [[liang2025dual]] states this question as a conjecture, so there is no conjecture note to embed and the question is stated here in words. What is missing for a precise statement is a formal account of the objects the question relates: a set of demonstrators, each with an unknown error rate or label distribution; the subset of inputs on which two or more demonstrators overlap; a target task whose labels are not trusted; and a criterion for what it means for an in-context model to infer relative reliability — for example, ranking demonstrators by accuracy, weighting their labels, or selecting the more reliable labels on a new input.

[[dutta2024annotator]] notes in its related work that generative annotator models give each annotator a concealed error rate and estimate those rates together with latent ground truth by expectation maximization, and that CrowdTruth scores annotators by agreement with other annotators. The noisy in-context learning papers cited below each study a single noisy source or score an individual demonstration; none of [[cheng2024exploring]], [[frei2024trained]], [[kang2024incontext]], [[dutta2024annotator]], [[gao2024noise]] and [[liang2025dual]] asks how much shared input is needed before an in-context model can tell which of several imperfect demonstrators to trust without being given any trusted label.

## What is known

The closest results in [[cheng2024exploring]], [[frei2024trained]], [[kang2024incontext]], [[dutta2024annotator]], [[gao2024noise]] and [[liang2025dual]] separate into single-source noise in synthetic regression and classification, adaptation with a clean subset, per-annotator consistency without trusted labels, and likelihood-based cleaning of individual demonstrations.

[[cheng2024exploring]] study in-context linear regression under several label-noise distributions (symmetric additive, multiplicative and salt-and-pepper). The transformer is trained on synthetic prompts, and the experiments vary the noise family, magnitude and training noise while keeping one noisy source per prompt; appendices study non-i.i.d. outlier noise, polynomial regression of degrees 2 to 5, and input dimensions 3, 5 and 10.

![[Symmetric additive label noise leaves in-context linear regression robust up to a threshold]]

![[Training on Gaussian label noise improves in-context regression robustness]]

[[frei2024trained]] give a theoretical single-source result: a convex single-layer linear transformer is pretrained on class-conditional Gaussian mixture tasks and evaluated on prompts whose labels are flipped independently with one probability. The paper proves both memorization of the noisy in-context examples and test error near the flip rate in a high-noise, high-dimensional regime. The first step, convergence in direction to the max-margin solution, is the following result.

![[Gradient descent on the convex linear transformer converges in direction to the max-margin solution]]

![[Trained linear transformers memorize noisy in-context examples yet classify near the noise rate]]

[[kang2024incontext]] formulate classification with a noisy retrieval set and a small clean subset of the training data. Correction, weighting, reordering and selection use a classifier trained on the clean subset, and rectification fine-tunes GPT-2-large on sequences of noisy demonstrations built from that subset. The clean subset is a source of trusted labels, and the retrieval set is a single corrupted stream rather than several demonstrators with overlapping inputs.

![[Rectification with a small clean subset improves in-context classification under label noise]]

[[dutta2024annotator]] is the closest result to reliability inference without trusted labels. For each human annotator separately, its ARTICLE method places ten of that annotator's own labels in an in-context prompt and predicts the annotator's remaining labels; the F1 score is a proxy for self-consistency, and annotators below a threshold are removed. Even in the sampled Toxicity Ratings data, where the paper keeps each set of 20 comments annotated by the same five annotators, the method models each annotator from their own labels and never uses cross-annotator overlap to compare error rates.

![[In-context self-consistency identifies inconsistent annotators without trusted labels]]

[[gao2024noise]] show that noisy annotations degrade in-context text generation, and its Local Perplexity Ranking method replaces demonstrations whose model perplexity is high relative to their semantic neighbours. The ranking is over individual input–output pairs and relies on the assumptions that clean annotations are the majority and that similar examples share inherent perplexity.

![[Noisy labels degrade in-context text generation when demonstrations are selected by existing retrievers]]

![[Local perplexity ranking replaces noisy text generation demonstrations]]

[[liang2025dual]] also score individual demonstrations without trusted labels, using a dual-debiasing Sample Cleanliness Score to remove likely noisy examples before retrieval. The paper observes in its derivation that, when no ground-truth annotation is available and two observed annotations are given for the same input, the intrinsic-debiased per-token loss can order which annotation mismatches the input more. Its main experiments still have one annotation per query and do not compare annotators or exploit overlap among several demonstrators.

![[Dual debiasing scores noisy text generation demonstrations without trusted labels]]

[[cheng2024exploring]] report that under symmetric additive noises transformers perform better than the baselines in its synthetic regression task, and [[frei2024trained]] prove benign overfitting in context under label flipping. [[kang2024incontext]] report that rectification maintains classification accuracy with a clean subset, [[dutta2024annotator]] report that per-annotator self-consistency identifies inconsistent annotators, [[gao2024noise]] report that Local Perplexity Ranking improves performance under noisy demonstrations, measured by exact match on the four question-answering and reading-comprehension tasks and BLEU on the two code-generation tasks, and [[liang2025dual]] report that its Sample Cleanliness Score pipeline performs comparably to a clean corpus up to high noise. None of these papers varies overlap among several noisy demonstrators, estimates their relative reliability, or tests whether overlap is what lets a model do so.

## What a solution would have to show

A solution would have to do all of the following, and [[cheng2024exploring]], [[frei2024trained]], [[kang2024incontext]], [[dutta2024annotator]], [[gao2024noise]] and [[liang2025dual]] leave each part open.

1. **Define and prove identifiability from overlap.** State a data model with several demonstrators, each with an unknown error rate or confusion matrix, labelling overlapping subsets of inputs, and no trusted labels. Then characterize when their relative reliability is identifiable: which overlap patterns (for instance a connected overlap graph, or three or more demonstrators with conditionally independent errors) and which restrictions on error rates suffice. The generative annotator models mentioned by [[dutta2024annotator]] estimate each annotator's error rate together with latent ground truth by expectation maximization, but they are not in-context models and are not analyzed as a prompt phenomenon; the pairwise ordering observation of [[liang2025dual]] orders two labels on one input rather than several demonstrators with persistent error rates.
2. **Separate relative accuracy from consistency and from model priors.** [[dutta2024annotator]] measures whether one annotator's labels are easy to predict from ten of their own labels, which is consistency rather than relative correctness, and the paper notes that justified disagreement and model bias limit that proxy. [[gao2024noise]] assumes a clean majority and neighbourhood-shared perplexity, while [[liang2025dual]] debiases the language model's own likelihood. A solution must show that inference from overlap reflects relative reliability rather than the model's prior preference for some labels or some styles of annotation.
3. **Say how much overlap is enough.** Both theory and experiment would have to relate the amount of shared input (the number of shared items, the fraction of each demonstrator's labels shared, or the number of demonstrators) to the accuracy of the inferred ranking and to the downstream query error, across noise levels and numbers of classes. The single-source settings of [[cheng2024exploring]] and [[frei2024trained]] give no such dependence, and [[kang2024incontext]] substitutes a clean subset for overlap instead of asking how overlap could replace it.
4. **Run an experiment that isolates overlap.** Build prompts containing several demonstrators on overlapping inputs, vary the overlap and the relative reliability without providing any trusted labels, and measure whether the model ranks or weights the demonstrators better than chance and better than baselines using only each demonstrator's own consistency, a clean-majority assumption or a single demonstration pool. The experiment must hold the total number of demonstrations and the model fixed while changing overlap, so that any gain can be attributed to overlap rather than to more demonstrations or to a clean subset. None of the cited papers performs this manipulation.

## Approaches tried

- **Single-source noise tolerance and theory** ([[cheng2024exploring]], [[frei2024trained]]): show robustness or benign overfitting when every demonstration label is corrupted by one noise distribution or one flip probability. They stop at a single noise source and synthetic function or class-conditional Gaussian tasks, with no demonstrators of differing reliability and no overlap.
- **Adaptation with trusted clean labels** ([[kang2024incontext]]): uses a small clean subset to weight, correct or rectify labels and maintains classification accuracy under noisy retrieval. It stops where no clean subset exists and does not use overlap between label sources.
- **Per-annotator in-context consistency** ([[dutta2024annotator]]): identifies inconsistent human annotators without trusted ground-truth labels by predicting each annotator's remaining labels from ten of their own annotations. It stops at self-consistency rather than relative accuracy, does not use cross-annotator overlap in its score, needs enough labels per annotator, and evaluates subjective offensive-speech data where disagreement can be justified.
- **Likelihood-based demonstration cleaning** ([[gao2024noise]], [[liang2025dual]]): uses model perplexity or debiased negative log-likelihood to rank or filter individual demonstrations without trusted labels. It stops at one annotation per query in the main experiments; the clean-majority and neighbourhood assumptions leave open how several noisy demonstrators with overlap would be compared, and [[liang2025dual]]'s observation about two annotations on one input is not tested as annotator-reliability inference.

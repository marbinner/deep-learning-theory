---
type: concept
summary: "Comparing the representations of two models, such as a base model and its fine-tuned version."
home: "[[Interpretability]]"
prerequisites: ["[[Transcoders and crosscoders]]", "[[Sparse autoencoders]]"]
frameworks: []
models: []
architectures: ["[[Transformers]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> Model diffing compares two models — most often a model and a version of itself — to surface what the second one changed, and the two methods that have been compared on it, a crosscoder trained on both models and API-only pipelines over their outputs, each find real differences that the other misses, but most of what the crosscoder finds is not interpretable and neither method finds a difference that does not appear in the outputs.

**Model diffing** is the comparison of two models to find out how they differ: which features, behaviours or representations one has and the other does not. The source of the method is a safety argument: a model that has been deployed can be reviewed not on its own but as an incremental change from the model before it, the way software is reviewed as a diff ([[Lindsey et al. 2024]], Section 4.1). The source calls comparing a finetuned model with the base model it was finetuned from an important application of model diffing, and says the recent results it cites offer hope that finetuning induces a small set of changes in a model amidst a background of mostly unchanged structure ([[Lindsey et al. 2024]], Section 4.1; [[A finetuned model keeps the mechanisms of the model it was finetuned from]]). The field has more than the two ways this page names. A [[Crosscoder]], one sparse dictionary trained on the residual streams of both models, gives a feature set shared between the models and one specific to each, and is one way that reads the models' internals ([[Lindsey et al. 2024]], Section 4.3). An API-only pipeline, which needs no access to the models' internals, collects their outputs on a shared set of prompts and turns the differences between the paired responses into hypotheses: either an LLM extracts and clusters them, or a sparse autoencoder on a third "reader" model selects the features whose activation frequency differs most between the two models ([[Kempf et al. 2026]], Section 2). The same paper also tries a third API-only pipeline that diffs the two models' logprobs token by token, finding the positions where they disagree most, and needs access to at least the top logprobs of both models ([[Kempf et al. 2026]], Appendix E). The subject is young and the evidence is thin: the crosscoder source calls its own results preliminary, and most of the model-specific features it finds are not interpretable ([[Lindsey et al. 2024]], the note's opening and Section 4.3).

## Intuition

Take a model and a version of it, such as Claude 3 Sonnet and the base model it was finetuned from. If finetuning changes little — and recent results suggest it does, or at least that what it changes is easily reversible ([[Lindsey et al. 2024]], Section 4.1) — then the source expects the two models to share most of their structure. A [[Crosscoder]] is a dictionary trained on both models at once, one encoder reading the activations of each and one decoder reconstructing each ([[Crosscoder]]). A feature that is present in both models is one feature with a large decoder norm in both; a feature that only one model has is a feature with a large decoder norm in one and a small one in the other. The diff is then the two sets of model-specific features, and the source reports that this is exactly the structure the one-million-feature crosscoder finds: features cluster into base-specific, finetune-specific and shared groups ([[Lindsey et al. 2024]], Section 4.3).

The API-only view takes the same question to the outputs. Both models answer the same prompts; the differences between the paired answers are the diff. An LLM can read each pair and say what differs, and recurring differences cluster into hypotheses of the form "model A does X more than model B" ([[Kempf et al. 2026]], Section 2). A sparse autoencoder on a reader model gives an interpretable description of each response, and the features whose activation frequency differs most between the two models' responses are the candidates. Neither API-only view sees the models' internals, so a difference that does not change what the models say is invisible to both — a limitation the Gemma experiment below makes concrete.

## The smallest model that shows it

The smallest worked case is the two-layer one in the crosscoder source, applied to a diff rather than to layers: a model and its finetuned version, one dictionary trained on the residual stream of one layer in each. The crosscoder reads and writes to the residual stream at the layer it reads ([[A crosscoder reconstructs the residual stream at each layer it reads]]), and its features have a decoder norm in each model. Reading the relative norms off the two models separates the features into three groups: shared, base-specific and finetune-specific. In the experiment the source runs, the groups are four to five thousand specific features for each model out of a total of one million, and the shared features' decoder vectors are highly aligned in the two models in almost all cases ([[Lindsey et al. 2024]], Section 4.3). The examples the source gives are interpretable — a refusal feature that activates on dangerous requests is finetune-specific, and two of them are base-model-specific — but the source says the majority of the model-exclusive features are not immediately interpretable.

The same experiment repeated over three models of increasing size, at ten layers each, replaces the two models by a grid of (layer, model) pairs and reads the shared structure off a nonnegative matrix factorization of the decoder norms: one component covers the early layers of all three models, another the late layers of all three, and two separate the middle layers of the smallest model from those of the larger two, which the source reads as suggesting that qualitatively new representations emerge in middle layers as scale increases ([[Lindsey et al. 2024]], Section 4.4).

## Formal statement

The procedure is a definition: comparing two models to surface what the second one changed.

![[Model diffing (definition)]]

The evidence is empirical and comes in three kinds: what a crosscoder finds between a base model and its finetuned version, what the API-only pipelines find between two models, and what each method misses.

The crosscoder diff of a finetuned model against its base:

![[A crosscoder separates shared and model-specific features of a base model and its finetuned version]]

The same diff over three scales:

![[A crosscoder of three models groups their (layer, model) pairs into components]]

The comparison of the two API-only pipelines, on three setups:

![[Simple LLM baselines are competitive with sparse autoencoder features for model diffing]]

And the diff that neither pipeline finds, because the behaviour does not manifest in the outputs:

![[Neither API-only diffing method detects the hidden gender assumption of a finetuned model]]

A third family of methods diffs the models' outputs through a sparse autoencoder trained on a separate reader model, rather than through their internals. On three axes of change — a model family against frontier models, a finetuned model against its base, and an evaluation prompt against the default — the sparse-autoencoder latents surface differences with a higher average judge-verified frequency than the two LLM baselines the paper constructs, which cost two to eight times more tokens than the SAE method ([[Jiang et al. 2026]], Section 4.1).

![[Sparse autoencoder features surface larger model-output differences than LLM baselines]]

## Evidence and limits

The evidence is limited everywhere, and each source says so: the crosscoder note calls itself a preliminary research update, and the Jiang paper says its methods are by no means definitive. The crosscoder note describes itself as a research update, work presented in the spirit of a lab meeting rather than a full paper, and its model-diffing experiments are two: one pair of models and one grid over three scales. Most of the model-specific features the one-million-feature crosscoder finds are not immediately interpretable, and the interpretable examples the source gives are cherry-picked ([[Lindsey et al. 2024]], Sections 4.3 and the note's opening). The source warns that, when causally masked crosscoders are used for circuit analysis, the causal graph they imply may differ from the mechanism the model actually uses, even when the two predict the same activations at every layer ([[Lindsey et al. 2024]], Section 5.2).

The LLM-based pipeline gives more abstract hypotheses and higher acceptance rates; the SAE-based pipeline pinpoints specific tokens and syntax, and each pipeline finds differences the other does not — on the Qwen finetune, only the LLM-based method surfaces that the finetuned model gives much shorter responses and identifies its factual hallucinations, while the SAE-based method captures finance-specific patterns it does not ([[Kempf et al. 2026]], Sections 4.1 and 4.3). The two reach comparable held-out accuracy and frequency, and the source reads them as complementary rather than as one better than the other (Section 4.3). Both are bounded by what the models' outputs reveal: the hidden gender assumption a Gemma finetune was trained to make is never surfaced by either, because on the prompt distribution it appears rarely and inconsistently, both judges put the base model's rate above the finetuned model's, and the source says a difference that does not manifest in the outputs cannot be surfaced regardless of method (Section 4.1 and Appendix D). Its evaluation leans on an LLM judge, which the source notes can be unreliable, and the methods have not been stress-tested to serve as standalone audit techniques (Section "Limitations").

The sparse-autoencoder diff of [[Jiang et al. 2026]] is a third method, and its comparison is against two constructed LLM baselines rather than against every method that could surface a difference. It reads the models' outputs through a sparse autoencoder trained on a third model, the reader, so it is not a diff of the models' own internals; its hypotheses are more granular than the LLM baselines' and, on two-model comparisons, its coverage of the target's unique qualities is similar to or slightly worse (Appendix D.4). Its results depend on the latents the reader's sparse autoencoder learns, which depend on its training data and affect the hypothesis space, and on feature absorption, which the source lists among its limitations and cites Chanin et al. (2024) for (Section 6).

No figure of this wiki plots a model diff, so this page shows none.

## Relation to other ideas

The method rests on the machinery of [[Transcoders and crosscoders]]: a [[Crosscoder]] is a dictionary trained on several layers or models at once, and the diff is its model-specific features. Its parent is the [[Sparse autoencoders|sparse autoencoder]], and the API-only pipelines use one as a reader; what the dictionaries find is subject to the limits of [[Evaluating sparse autoencoders]], and the risk that a finding is an artefact of the method is what [[Interpretability illusions]] describes. The crosscoder source itself warns how far its own examples reach: the interpretable features it shows for the Sonnet diff are cherry-picked, and the majority of the model-exclusive features it finds are not immediately interpretable ([[Lindsey et al. 2024]], Section 4.3).

The crosscoder source lists among the questions it wants answered the extent to which neurons, features and circuits are universal across models ([[Lindsey et al. 2024]], Section 4.1) — the question of [[Universality in interpretability]], whether a mechanism found in one model recurs in another. It reports that recent work finds finetuning mostly preserves representational structure, which is why a diff is expected to be small ([[Lindsey et al. 2024]], Section 4.1). The safety motivation connects the subject to the alignment work on [[Emergent misalignment]]: the Qwen organism of [[Kempf et al. 2026]] is a narrow finetune of that kind, and both API-only methods do surface its risky financial advice (Section 4.1). The questions the crosscoder source itself lists as open are of this kind: how features change over training and when they form, whether two training runs of one model give the same features, whether a wider model has more features or the same ones packed less densely, and whether different architectures learn the same features — each of which "relies heavily on crosscoder-based model diffing", and whose results there the source calls "a bit mixed" ([[Lindsey et al. 2024]], Section 5.1). The Kempf source lists as open hybrid pipelines that combine the two methods, prompt curation targeted at a behaviour of interest, and diffing reasoning behaviour across models ([[Kempf et al. 2026]], Section "Outlook").
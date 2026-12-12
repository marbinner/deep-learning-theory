---
type: concept
summary: "Explanations of features and neurons written and scored by language models."
home: "[[Interpretability]]"
aliases: [Auto-interp, Automated interpretation, LLM-based interpretability]
prerequisites: ["[[Sparse autoencoders]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A language model can be asked to explain the features of a trained network in words and to judge its own explanations, and the scores this produces order some dictionaries above others but do not yet say which explanations are true.

**Automated interpretability** is the practice of having a language model write a natural-language explanation of a unit of a trained model — a neuron, or more often a latent of a [[Sparse autoencoder|sparse autoencoder]] — from the contexts that activate it, and then score the explanation without a human in the loop. It matters because the units it explains are numerous: a dictionary can have millions of distinct features, so that it is infeasible for a human to interpret each one by hand ([[paulo2024automatically]]). The idea is not new: in computer vision [[hernandez2022natural]] search for the description that maximizes the pointwise mutual information with the image regions a neuron fires on, where earlier automatic labelling could only assign a fixed set of concept labels, and find descriptions that agree with human annotations across architectures. In language models, the most successful early approach explained the neurons of GPT-2 with GPT-4 and scored each explanation by how much the simulated activations correlated with the true activations ([[paulo2024automatically]], citing Bills et al. 2023); [[paulo2024automatically]] turned the recipe into an open pipeline with cheaper scores; and [[karvonen2025saebench]] adopted it as one of the standard metrics for judging sparse autoencoders. What the scores measure, and what they miss, is the subject of this page; the scores in their place among the other measures of a dictionary are on [[Evaluating sparse autoencoders]].

## Intuition

A latent of a sparse autoencoder is a direction in a model's activation space that fires on some text and not on other text. Its interpretation is a sentence — "the token _short", "Python code", "deception" — that says when it fires. Reading a million such sentences by hand is impossible, so the field asks a language model to do two things instead: **write** the description, from a sample of the text that activates the latent, and **judge** it, by testing whether the description lets a model predict the latent's activations on text it has not seen.

The judging step is the one that gives the procedure its bite. An explanation is not taken on faith because it reads well; it is scored by whether, given the explanation, a scorer language model can tell which sequences activate the feature. The original score, simulation, asks the scorer to predict how strongly the feature fires at each token of a held-out context, and correlates the prediction with the true activations ([[paulo2024automatically]]). The cheaper scores introduced by [[paulo2024automatically]] ask the scorer to classify whole sequences as activating or not: detection asks about the sequence, fuzzing about which tokens in it are active, surprisal about whether the explanation lowers the scorer's cross-entropy on activating contexts, and embedding about whether the explanation retrieves activating contexts from among non-activating ones. The [[Automated interpretability score]] of [[karvonen2025saebench]] is the classification form of the same idea: the judge uses the description to predict which of a test set of sequences activate the latent, and the score is the accuracy of those predictions.

The picture behind these scores is that a good interpretation lets a scorer tell activating contexts from non-activating ones, which is what [[paulo2024automatically]] says an interpretation should be able to do. The scores differ in the question they ask of the scorer: whether a whole sequence activates the feature, which tokens in it are active, whether the explanation lowers the scorer's cross-entropy on activating contexts, and whether it retrieves activating contexts among non-activating ones. Each choice sees some failures of an explanation and misses others, which is why [[paulo2024automatically]] recommends scoring with more than one.

## The smallest model that shows it

There is no solvable model of automated interpretability in the wiki; the subject is a measurement procedure, and what is known about it is empirical. The smallest setting in which the procedure has been run end to end is a sparse autoencoder on the residual stream of a small language model: [[karvonen2025saebench]] trains dictionaries of 4k to 65k latents on the Pile and scores their latents with gpt-4o-mini as judge, an LLM that the paper does not name writing the description, and its Appendix E compares dictionaries trained on a fully trained Pythia-1B with ones trained on the same model at initialization. Both sets of dictionaries score higher than the weak baseline of reading the residual stream directly, the trained model's dictionaries score slightly higher on auto-interp, and they outperform the random model's dictionaries significantly on most supervised metrics, especially sparse probing and SCR ([[karvonen2025saebench]], Appendix E). The paper cautions that its metrics were designed for autoencoders trained on the same model, and that comparisons of a trained model's autoencoders with a randomly initialised model's are potentially misleading ([[karvonen2025saebench]], Appendix E).

## Formal statement

The procedure is fixed by the [[Automated interpretability score]], which states the framework [[karvonen2025saebench]] adopts from [[paulo2024automatically]]: a description is written from activating examples, and the score is the accuracy with which a judge uses it to predict the activation status of held-out sequences.

![[Automated interpretability score]]

The three results below say what the scores do and do not measure, in the settings where they have been measured.

![[An automated interpretation predicts held-out activations better than the neuron explanation does]]

![[Interpretations written from top examples miss the rest of the activation distribution]]

![[Correlational interpretation scores miss what a feature causes]]

## Evidence and limits

The evidence for the procedure is the body of results that report its scores, and its limits are the ways those scores can mislead.

**What the scores have shown.** Autoencoded latents are easier to explain than the neurons they come from: in Claude 3 Sonnet, a random selection of sparse-autoencoder features is significantly more interpretable than a random selection of the model's MLP neurons, both by held-out prediction and by an automated specificity rubric, which rates the features' activations as significantly more specific than those of the neurons of the previous layer ([[Sparse autoencoder features are more interpretable than neurons]]; [[templeton2024scaling]]), and the same ordering holds in the pipeline of [[paulo2024automatically]] ([[An automated interpretation predicts held-out activations better than the neuron explanation does]]). The scores move with the size of the dictionary: on the Gemma-2-2B suite of [[karvonen2025saebench]], the automated interpretability score and the loss recovered generally increase as the dictionary grows from 4k to 65k latents ([[Automated interpretability improves with dictionary size]]). And the scores agree with human judgements better than the five methods agree with each other on some features: in the study of [[paulo2024automatically]], fuzzing correlates with human scores best of the five methods (Spearman 0.69), then simulation (0.60) and detection (0.59), while surprisal and embedding reach 0.34 and 0.32.

**What the scores miss.** The score does not separate autoencoder architectures well: [[karvonen2025saebench]] reports that it often struggles to differentiate between architectures, and that quantitative metrics may not capture the qualitative insights of manual investigation ([[Automated interpretability does not separate autoencoder architectures]]). It is written from a sample of activating examples, and the sample decides what the explanation covers: an explanation written from the top-activating examples is specific but blind to the rest of the activation distribution, and scoring on those same examples hides the gap ([[Interpretations written from top examples miss the rest of the activation distribution]]). It measures correlation with activations, not cause: features whose value lies in what they cause the model to output score low on the correlational scores, and the correlational and intervention scores correlate only slightly ([[Correlational interpretation scores miss what a feature causes]]). And a description that predicts activations is not shown to be the concept the latent encodes: [[puri2025fade]] finds features with high activation-based scores whose Purity — whether the strong activations are exclusive to the ascribed concept — is low, and shows that the choice of the evaluating model matters, with models smaller than Llama-3.1-8B-Instruct likely insufficient for optimal performance ([[puri2025fade]]).

**The limits of the evidence.** Every number above comes from a handful of models — Gemma 2 9B, Llama 3.1 8B, Gemma-2-2B, Pythia, Claude 3 Sonnet — at the widths and layers the papers release, and the scores depend on the explainer and judge models chosen: [[paulo2024automatically]] finds that a larger explainer raises the scores, though the benefit tends to saturate above Llama 3.1 70B, whose explanations score like a human's, and [[puri2025fade]] finds that the agreement of an evaluating model with a GPT-4o reference rating varies widely across models, with models smaller than Llama-3.1-8B-Instruct likely insufficient for optimal performance. Neither score is a causal claim on its own: [[paulo2024automatically]] scores how well an interpretation predicts the effect of intervening on the feature, and [[puri2025fade]] scores whether manipulating the feature steers the model's output toward concept-related content, and FADE notes that its own four assumptions "will not always hold but are necessary simplifications for now."

## Relation to other ideas

- [[Sparse autoencoders]]: the latents that automated interpretability explains. The dictionary is what makes the procedure necessary — a dictionary can have millions of features, so that no one can read them by hand — and the scores of its interpretations are what can show that a dictionary is poor ([[paulo2024automatically]]).
- [[Evaluating sparse autoencoders]]: the automated interpretability score is one of the families of scores there, and the page's claim that no single score decides whether a dictionary is good is the same claim this page makes about the automated scores.
- [[Automated circuit discovery]]: the sibling automation. Circuit discovery automates finding which components matter for a behaviour; automated interpretability automates naming the components in words.
- [[Feature splitting and absorption]]: what happens to the descriptions as dictionaries grow. [[puri2025fade]] finds that the 65K Gemma Scope descriptions score lower on every metric than the 16K ones and hypothesizes that a finer-grained decomposition makes the concept harder for the explainer to articulate, while [[karvonen2025saebench]] finds the automated interpretability score rising with width.
- [[Superposition]]: the reason the units need explaining at all. If a neuron mixes several features, its description is a mixture, and no single sentence captures it; sparse autoencoders were proposed to decompose the polysemantic representation into features each of which has a description of its own.
---
type: concept
summary: "Whether the attention weights of a model say which inputs its prediction depends on: the two tests the question was put to, what each found, and why the evidence conflicts."
home: "[[Interpretability]]"
prerequisites: ["[[Attention mechanism]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Attention weights are used to explain predictions, but the two tests that would make them faithful explanations — agreement with feature-importance measures, and prediction change under counterfactual attention — fail on the models studied: [[jain2019attention]] found the correlations weak and inconsistent and the predictions hard to move, and [[serrano2019attention]] found attention a noisy importance ranking that gradient-based rankings beat; [[wiegreffe2019attention]] showed the counterfactual argument rests on a definition of explanation, and [[pruthi2020learning]] showed the weights can be trained away from the tokens a model still uses, deceiving human auditors.

**Attention as explanation** is the practice of reading a model's [[attention map]] as an account of its decision: the tokens that receive the most weight in the layer that produces the output are taken to be the tokens the model attended to, and the heatmap they draw over the input is taken to say why the model predicted what it did. The practice matters because attention is the layer whose structure looks most like the explanation a reader wants, and because the heatmap can be produced by anyone with access to the weights, at no cost to the model owner. Whether it means anything is an empirical question, and the four studies below tested it in different ways: [[jain2019attention]] reports the tests fail, [[serrano2019attention]] reaches the same concern by a different test, [[wiegreffe2019attention]] disputes what one of the tests settles, and [[pruthi2020learning]] shows the weights can be trained away from the tokens a model still uses. The disagreement over what the tests show is this article's reading of them; it is about what an explanation is, as much as about the weights.

```figure
id: attention-explanation-chain
title: The claim that attention explains rests on a chain of three links
about: A schematic of the Intuition section of the article "Attention as explanation": the claim that attention explains, resting in turn on the three links the Intuition names — the weights measure contribution, the weights are the model's own account, and the reader takes the heatmap for the mechanism — with the tests of the three embedded result notes attached to the links they test, as the article's Intuition and Formal statement sections say.
frame: -0.5 .. 12.5 | 0 .. 3.6
box: (0.4, 2.5) (3.4, 3.2) | the weights measure contribution
box: (4.3, 2.5) (7.7, 3.2) | the weights are the account
box: (8.6, 2.5) (11.6, 3.2) | the reader trusts the heatmap
arrow: (3.4, 2.85) (4.3, 2.85) | | second
arrow: (7.7, 2.85) (8.6, 2.85) | | second
box: (0.4, 0.7) (3.4, 1.8) | correlation: weak | grey
box: (4.3, 0.7) (7.7, 1.8) | counterfactuals: unchanged | grey
box: (8.6, 0.7) (11.6, 1.8) | auditors deceived | grey
arrow: (1.9, 1.8) (1.9, 2.5) | tests the link | left
arrow: (6, 1.8) (6, 2.5) | tests the link | left
arrow: (10.1, 1.8) (10.1, 2.5) | tests the link | left
```

## Intuition

This article organizes the evidence by a chain of its own: the claim that attention explains rests on the weights measuring how much each input contributes to the output, so that the tokens with high weight are the important inputs, so that the heatmap is a faithful account of the decision. The chain has three links, and the studies below test each of them in turn.

The first link is that the weights measure contribution. The test is correlation: score each input by an independent measure of importance — the gradient of the output with respect to it, or its effect on the output when removed — and ask how well the two rankings agree ([[jain2019attention]], Section 4.1). The second link is that the weights are the model's own account: change the weights to a different distribution and the prediction should change as the new weights say it would. The test is counterfactual: permute the weights, or search for a distribution that keeps the output the same while differing maximally from the observed one ([[jain2019attention]], Section 4.2; [[serrano2019attention]] erases weights at the attention layer and asks when the decision flips). The third link is that a reader takes the heatmap for the mechanism: a human auditor shown the highlighted tokens believes they are what the model used ([[pruthi2020learning]], Section 5).

The four studies take different positions on the links: [[jain2019attention]] reports failures on the first two links, [[serrano2019attention]] reports similar cause for concern by a different test — erasure at the attention layer — and [[wiegreffe2019attention]] disputes that the counterfactual test on the second link settles anything, while [[pruthi2020learning]] asks a different question — whether the scores necessarily indicate the features that influence the prediction — and shows the third link, the reader's trust in the heatmap, can be exploited deliberately.

## The smallest model that shows it

The erasure test of [[serrano2019attention]] is small enough to state in full, and it is the cleanest form of the second link. A model classifies a sequence of tokens; its final attention layer puts weights over the sequence's representations, and the output is the weighted sum of the representations' values. The weights imply a ranking of the inputs: sort them from largest to smallest weight. The test erases inputs from the top of that ranking — zero the representation, renormalize the remaining weights — and asks how far down the ranking one must go before the model's decision flips. If the attention ranking is a good importance ranking, erasing its top items should flip the decision with fewer removals than competing rankings; the paper finds that attention rankings often fall short of this.

Two facts the paper reports show the ranking is not faithful. First, erasing the single highest-weighted input rarely flips the decision at all: in the vast majority of test instances the classification is unchanged (Table 2 of [[serrano2019attention]]). Second, when several inputs are erased, the attention ranking does flip the decision earlier than a random ranking often does, but far later than the gradient ranking: the gradient-based ranking — score each input by the gradient of the output — finds smaller decision-flipping sets for ten of the sixteen models with encoders, and for every encoder model it flips faster at least 1.6 times as often (Section 5.4). The paper hypothesizes that a recurrent encoder redistributes the classification signal across the contextualized representations, which might at least partly explain the late flips, and notes that "attention weights for a contextualized representation do not necessarily map neatly back to the original tokens" (Section 5.6).

The counterfactual test of [[jain2019attention]] shows the same failure on a different model. Permuting the attention weights of an instance — reassigning each weight to a different token while keeping the hidden states fixed — often changes the prediction little even where the original attention was peaked on one token (Section 4.2.1). And an adversarial search finds attention distributions close to the maximum the [[Jensen-Shannon divergence (definition)|Jensen–Shannon divergence]] allows (0.69), while the output's [[Total variation distance|total variation distance]] from the original stays within a small threshold (0.01 for text classification, 0.05 for question answering) — for a significant number of examples (Section 4.2.2). The counterfactual experiments show that, for many instances, quite different attention distributions can yield predictions within the stated thresholds; they do not show that the prediction is independent of the weights in every case, and the paper itself notes that on the Diabetes task perturbing the attention weights when the patient is inferred to be diabetic does change the output (Section 4.2.1).

## Formal statement

The three results below are each stated in their own note, with the passage of the source that states them.

The first result is the negative finding on the correlations and the counterfactuals, over the BiLSTM encoders and the English datasets the source tested — text classification, question answering and natural language inference:

![[Attention weights do not explain predictions in the tested NLP models]]

The second result qualifies the counterfactual argument: the adversarial distributions exist, but they fail a diagnostic the trained attention passes, and the paper reads this as the trained weights carrying information the adversary cannot hack:

![[Adversarial attention distributions fail a diagnostic the trained attention passes]]

The third result is the manipulation: attention mass can be trained away from designated tokens the model keeps relying on, and the manipulated heatmap deceives human auditors:

![[Attention mass can be trained away from tokens the model still uses]]

## Evidence and limits

The evidence is an empirical question, and every study states the models and datasets it covers. [[jain2019attention]] tests BiLSTM, average and convolutional encoders over English text classification, question answering and natural language inference datasets — SST, IMDb, ADR tweets, 20 Newsgroups, AG News, the MIMIC discharge-summary tasks Diabetes and Anemia, CNN/DailyMail question answering, bAbI tasks 1–3 and SNLI (Table 1) — and finds the correlations weak and inconsistent for the BiLSTM but much stronger for the average (weighted-sum) encoder, which the paper hypothesizes is because BiLSTM hidden states potentially incorporate information from all words; its own summary is that attention's ability to explain is "at best, questionable — especially when a complex encoder is used" (Section 6). [[serrano2019attention]] tests hierarchical and flat attention networks over four text-classification datasets, with recurrent, convolutional and no encoders, and finds attention a noisy importance ranking, the recurrent encoders keeping their decision longest under erasure; its limitations include the coarse decision-flip signal, which the paper says is likely unusable for tasks with a large output space (Section 6). [[wiegreffe2019attention]] reproduces the binary-classification subset with the same single-layer BiLSTM setup and finds the per-instance experiments overstate the manipulability. [[pruthi2020learning]] tests classification and sequence-to-sequence models on manipulation and a three-annotator human study.

The limits are the shape of the disagreement. [[jain2019attention]]'s counterfactual experiments detach the attention distribution from the parameters that computed it; [[wiegreffe2019attention]] argues that this "degrades the model itself" and removes the linkage that motivates the explanation, and that existence of an alternative explanation does not entail that the original is not one (Section 2.1). [[wiegreffe2019attention]] argues that whether attention is an explanation depends on the definition one is looking for: under transparency or interpretability, the exclusivity requisite of [[jain2019attention]] is well-defined and its counterfactual framework has value; under plausible-rationale explainability, the argument from non-exclusivity does not hold ([[wiegreffe2019attention]], Sections 5, 6). Each paper names its own architectures: [[jain2019attention]] tests Bi-RNN, average and convolutional encoders (Section 2), [[serrano2019attention]] the hierarchical and flat attention networks with recurrent, convolutional and no encoders (Section 3), [[wiegreffe2019attention]] the single-layer BiLSTM (Section 3.1), and [[pruthi2020learning]] Embedding+Attention, BiLSTM+Attention and BERT (Section 4.2). [[wiegreffe2019attention]] reads its own diagnostic positively: the trained attention weights are useful guides for token-level models with no access to contextual information, which the paper takes to show they "encode some measure of token importance which is not model-dependent" (Section 3.4) and that the trained attention mechanisms "learn something meaningful about the relationship between tokens and prediction which cannot be easily 'hacked' adversarially" (Section 6).

## Relation to other ideas

The question is a case of [[Interpretability illusions]] — the page names the family after [[adebayo2018sanity]] and others, and none of the four studies classifies itself as an instance of it: on the reading of the page, the attention explanation is a method whose output looks like the mechanism behind a prediction and does not survive a control that changes what it is supposed to depend on, the control here being the permuted or erased attention weight. It sits beside [[Attribution methods]], which asks the same faithfulness question of gradient-based attribution maps and its axioms; the attention heatmap is an attribution that the model itself computes. [[adebayo2018sanity]] proposes randomization tests — comparing a saliency method's output on a trained model with its output on a randomly initialized or label-permuted one — and states that the methodology applies in generality to any explanation approach, though its experiments are on image classification. The weights themselves are the subject of [[Attention map]] and of the [[Attention entropy]] measures; the [[Interpretability illusions]] page names the family the four studies belong to, and [[Identifiability of an explanation]] names the property at issue when two incompatible attention distributions both pass the same standard of validity.
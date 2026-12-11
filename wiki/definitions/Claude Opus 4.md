---
type: definition
kind: object
family: trained-model
summary: "Anthropic's hybrid reasoning large language model of May 2025, which answers in a standard or an extended thinking mode and was deployed under the AI Safety Level 3 Standard."
axis: architecture
source: "[[Claude 4 system card]]"
locator: "Section 1, page 7"
# Release
developer: Anthropic
released: "2025-05"
modalities: [text, image]
# Pretraining
data: A proprietary mix of publicly available information on the Internet as of March 2025, non-public data from third parties, data from data-labeling services and paid contractors, data from Claude users who opted in, and data generated internally at Anthropic
# Post-training
reasoning-mode: switchable
review: draft
---

**Claude Opus 4** is a hybrid reasoning large language model from Anthropic, introduced in May 2025 together with Claude Sonnet 4. It answers either in a default standard thinking mode or in an extended thinking mode, which the user toggles and in which it spends more time reasoning through a problem; the card reports advanced capabilities in reasoning, visual analysis, computer use and tool use. It was trained on a proprietary mix of publicly available internet information as of March 2025, non-public data from third parties, data from data-labeling services and paid contractors, data from Claude users who opted in, and data generated internally at Anthropic. Anthropic elicited helpful, honest and harmless responses with a variety of techniques including human feedback, Constitutional AI and the training of selected character traits, and deployed the model under its AI Safety Level 3 Standard.

```quote
Claude Opus 4 and Claude Sonnet 4 are two new hybrid reasoning large language models from Anthropic. They have advanced capabilities in reasoning, visual analysis, computer use, and tool use.
```

## Remarks

- The card covers Claude Opus 4 and Claude Sonnet 4 together; this entry is for Opus 4. It is dated May 2025 and was revised on 16 July 2025 and 2 September 2025 (Changelog, page 2).
- The card gives no configuration file and no address for one, so `config` is empty, and it states none of the architectural numbers: no parameter count, depth, width, attention or feed-forward configuration, head count, vocabulary, context length or tied embeddings.
- The card reports visual analysis among the model's capabilities and evaluates the model on virology questions that include images (Section 7.2.4.4), so `modalities` lists text and image.
- The card does not say whether the weights are released and gives no licence for them, so `open-weights` and `license` are empty. It states no pretraining token count, optimizer, schedule, batch size, precision or multi-token-prediction objective, so those properties are empty too.
- The entry keeps the `architecture` axis that the family gives a trained model, but the card does not disclose the architecture itself, and every architectural property is left empty.
- The card names human feedback, Constitutional AI and the training of selected character traits as the methods of post-training. The wiki has no entry for Constitutional AI or for the training of character traits, and the card does not say that the human feedback trained a reward model, so `post-training` is empty; [[Reinforcement learning from human feedback]] is planned, but naming it would claim more than the card says.

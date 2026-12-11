---
type: result
summary: In GPT models trained on human chess games, linear probes recover the piece on each square with up to 99.6% accuracy, and subtracting a probed piece direction makes the model play moves legal on the board with that piece removed.
rigor: empirical
provenance: published
source: "[[karvonen2024emergent]]"
locator: "Sections 3.1 and 4.2, Tables 1 and 2"
assumes: ["[[Chess move-prediction task]]", "[[AdamW]]"]
unreported: [initialization]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Emergent world representations]]"]
review: draft
---

Two GPT models, of 8 and 16 layers with a 512-dimensional residual stream, trained on the [[chess move-prediction task]], encode the chess board linearly, relative to the player whose turn it is.

- **Probe.** A linear probe on the residual stream that classifies each of the 64 squares among 13 states, blank or one of six pieces in one of two colours, reaches $99.1\%$ accuracy in the 8-layer model and $99.6\%$ in the 16-layer model on games that the models were not trained on, against $75.0\%$ and $74.7\%$ for the same probe on randomly initialized models.
- **Intervention.** Subtracting the probe direction of a piece from the residual stream makes the model play moves legal on the board with that piece removed in $92.0\%$ of 5,000 cases for the 16-layer model and $90.4\%$ for the 8-layer model, against $40.5\%$ and $41.0\%$ without the intervention. The intervention is less clean than that: it also makes the positions of other pieces less distinct.

```quote
We train our probes on 10,000 games not found in the model’s training dataset. An additional set of 10,000 games, also excluded from the model’s training dataset, serves as our held out test set. As detailed in Table 1, the most accurate probe achieves a 99.6% accuracy in classifying the state of each square across the test games. [...] To evaluate our intervention, we sample five probabilistic moves from both the original and modified model at a temperature of 1.0. [...] Our intervention significantly outperforms our baseline as detailed in Table 2. However, the best intervention success rate obtained is 92%, indicating that there is potential for improved model intervention strategies.
```

## Method

The probe is linear: a $512 \times 13$ matrix per square and per layer, followed by a softmax, fitted on 10,000 games and tested on 10,000 further games, all excluded from the training set. The models are trained with AdamW at a maximum learning rate of $3 \times 10^{-4}$, with a batch of 100 and 600,000 iterations, and with weight decay 0.1 (Appendix A, Table 5); the paper names the prediction task but not the loss. Because the board is encoded relative to the player, one set of 64 probes is trained for the positions before a white move and another for the positions before a black move. The intervention adds a scaled probe direction to the residual stream of the layer's final MLP bias, which is the same as adding it to the residual stream at no extra inference cost, and 5 moves are sampled at temperature 1.0 for each of 5,000 boards with one piece removed from the model's internal state but not from the input string.

## Remarks

The paper follows [[nanda2023emergent]] in encoding each square as Mine, Yours or Empty rather than by absolute colour, and trains separate probes for the two players. It reports that the 8-layer model obtains peak board accuracy at layer 6, and that the 16-layer model does not obtain comparable accuracy until layer 12, so the deeper model uses twice as many layers to compute a more accurate board.

The paper's reason for the study is that the earlier Othello work had succeeded on synthetic games and failed on human games; it trains on 16 million human games, 120 times the Othello human dataset, and reports that both models play legal moves in $99.6\%$ and $99.8\%$ of cases.

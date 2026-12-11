---
type: result
summary: A linear probe on a chess-playing GPT classifies the players' Elo as below 1550 or above 2050 with up to 90.5% accuracy, and adding or subtracting a skill vector from contrastive activations raises or lowers the model's win rate.
rigor: empirical
provenance: published
source: "[[karvonen2024emergent]]"
locator: "Sections 3.2 and 4.3, Tables 1 and 3"
assumes: ["[[Chess move-prediction task]]", "[[AdamW]]"]
unreported: [initialization]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Emergent world representations]]"]
review: draft
---

In a 16-layer GPT model trained on the [[chess move-prediction task]], a linear probe on the residual stream classifies the players of a game as below Elo 1550 or above 2050 with $90.5\%$ accuracy, against $69.3\%$ for the same probe on a randomly initialized model; for the 8-layer model the accuracies are $88.6\%$ and $70.2\%$. Adding a skill vector taken from contrastive activations raises the model's win rate against Stockfish level 0 from $69.6\%$ to $72.3\%$ on a standard board and from $16.7\%$ to $43.2\%$ on a board initialized with 20 random moves, a factor of $2.6$; subtracting the vector lowers the win rate to $11.9\%$ and $5.9\%$.

```quote
To better evaluate the model’s understanding of player skill, we trained a probe on a classification task, where it had to classify players as below Elo of 1550 or above 2050. As detailed in Table 1, a probe trained on the real model performs significantly better than a probe trained on a randomly initialized model, suggesting that the trained model learns to estimate player skill in order to better predict the next character. [...] In the randomly initialized board, both models perform significantly better with a positive skill intervention. The 8 layer model’s win rate improves by 2x, and the 16 layer model’s win rate improves by 2.6x.
```

## Method

The probe is linear and is trained on the Elo ratings of the two players, as a two-class problem with the threshold at 1550 and 2050, on positions between turns 25 and 35, since player skill is hard to read early in a game. The intervention adds a skill vector, scaled by a constant, to the MLP bias of a layer, which applies it at every token. The vector used for the win rates comes from contrastive activations: the average activation on 2,000 high-skill games minus that on 2,000 low-skill games. The paper also derives a vector from the probe's high-skill and low-skill directions, and reports that the contrastive vector is the more successful of the two (Appendix C). The win rates are over 5,000 games against Stockfish 16 level 0, and the paper reports that the model still plays legal moves in over $98\%$ of cases after the intervention.

## Remarks

The paper says that the model learns to estimate player skill *in order to* better predict the next character, which is its interpretation of the probe's accuracy; the evidence that the vector is used is the intervention. It reports that an excessively large intervention makes the model output illegal moves and random characters, and offers as a possible explanation for the small effect on the standard board that the average skill of the training games, 1,690 Elo, is above the model's own strength.

The probe's target is a labelled variable of the dataset, the Elo of the players, not a quantity that the next-character objective mentions; the paper's reading is that the model estimates it as a latent variable of the game.

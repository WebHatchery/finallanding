# The Final Landing — Campaign Pacing Report

Headless campaigns played by the scripted colony AI (`src/autoplay.rs`) through the same commands as the player. Estimated hours assume the documented speed mix of 5.2 real minutes per in-game day, before pauses.

| Site | Difficulty | Seed | Act start days | Final day | Est. hours | Outcome | Pop (peak) | Deaths | Births | Techs | Relics | Expeditions | Friendships | Mood |
| --- | --- | ---: | --- | ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| verdant_basin | standard | 11 | 1 / 23 / 61 / 123 / 197 | 281 | 24.4 | Victory (rootbound) | 28 (28) | 0 | 3 | 62 | 110 | 70 | 25 | 58 |
| frost_shelf | standard | 23 | 1 / 24 / 61 / 122 / 213 | 326 | 28.3 | Victory (ascendant) | 21 (21) | 2 | 3 | 65 | 125 | 79 | 14 | 65 |
| ashen_steppe | standard | 37 | 1 / 15 / 61 / 95 / 180 | 245 | 21.2 | Victory (beacon) | 30 (30) | 0 | 4 | 61 | 98 | 58 | 21 | 57 |
| verdant_basin | gentle | 41 | 1 / 14 / 61 / 103 / 142 | 202 | 17.5 | Victory (beacon) | 12 (12) | 1 | 0 | 54 | 91 | 40 | 3 | 48 |
| verdant_basin | harsh | 53 | 1 / 80 / 87 / 157 / 202 | 242 | 21.0 | Victory (beacon) | 26 (26) | 0 | 2 | 47 | 85 | 31 | 19 | 43 |

## Late-campaign activity

Durations are active simulation days with mixed-speed hours estimated at the documented 5.2 minutes per day. Decision counts list new blueprints / research-focus changes / expedition calls / policy changes / votes; repeated no-op plans are excluded.

| Site | Difficulty | Seed | Act IV active time | Act IV decisions | Act V active time | Act V decisions |
| --- | --- | ---: | --- | ---: | --- | ---: |
| verdant_basin | standard | 11 | 74 days (6.4 h) | 7 / 11 / 17 / 19 / 1 | 84 days (7.3 h) | 14 / 19 / 22 / 0 / 0 |
| frost_shelf | standard | 23 | 91 days (7.9 h) | 6 / 11 / 20 / 5 / 1 | 113 days (9.8 h) | 12 / 20 / 30 / 10 / 0 |
| ashen_steppe | standard | 37 | 85 days (7.4 h) | 6 / 13 / 19 / 5 / 1 | 65 days (5.6 h) | 15 / 16 / 17 / 5 / 0 |
| verdant_basin | gentle | 41 | 39 days (3.4 h) | 2 / 4 / 14 / 0 / 1 | 60 days (5.2 h) | 7 / 14 / 24 / 2 / 0 |
| verdant_basin | harsh | 53 | 45 days (3.9 h) | 7 / 4 / 9 / 13 / 1 | 40 days (3.5 h) | 10 / 8 / 8 / 6 / 0 |

## Divergence vote

Projected support is recorded immediately before the scripted vote. Scores sum individual support; yes counts are survivors with positive support. Autoplay chooses the future with the most yes votes, breaking ties by score.

| Site | Difficulty | Seed | Deaths at vote | Lifeboat beacon | Beacon (score; yes) | Rootbound (score; yes) | Ascendant (score; yes) | Proposed | Passed? |
| --- | --- | ---: | ---: | --- | ---: | ---: | ---: | --- | --- |
| verdant_basin | standard | 11 | 0 | yes | +0.57; 10/18 | +1.19; 12/18 | -1.76; 5/18 | rootbound | yes |
| frost_shelf | standard | 23 | 1 | yes | -0.74; 2/10 | -0.31; 3/10 | +1.05; 6/10 | ascendant | yes |
| ashen_steppe | standard | 37 | 0 | yes | +1.00; 7/16 | -0.87; 7/16 | -0.13; 6/16 | beacon | no |
| verdant_basin | gentle | 41 | 0 | yes | +0.34; 8/12 | +0.46; 5/12 | -0.80; 3/12 | beacon | yes |
| verdant_basin | harsh | 53 | 0 | yes | +0.82; 11/16 | -0.14; 9/16 | -0.68; 7/16 | beacon | yes |

## Discovery

Each landing draws its own native species; the colony finds them in an order set by where their territories fall. Inspired technologies are revealed by gathering those species.

| Site | Seed | Native species | Order found | Inspired techs revealed / researched |
| --- | ---: | --- | --- | ---: |
| verdant_basin | 11 | Spinegrass, Glassvine, Limestone, Basalt, Rust Iron, Singing Quartz, Shellbacks, Sweetpods, Ember Tubers, Glyph Stones, Crystal Archive, Dormant Engine, Silkreed, Barkweave | Shellbacks → Basalt → Spinegrass → Singing Quartz → Sweetpods → Crystal Archive → Glyph Stones → Dormant Engine → Ember Tubers → Limestone → Glassvine → Silkreed → Barkweave | 19 / 19 |
| frost_shelf | 23 | Spinegrass, Glassvine, Glassrock, Sunstone, Singing Quartz, Cobalt Glass, Glowfruit, Ember Tubers, Sweetpods, Crystal Archive, Glyph Stones, Barkweave, Shellbacks, Dormant Engine | Sunstone → Sweetpods → Spinegrass → Singing Quartz → Glassrock → Ember Tubers → Barkweave → Glyph Stones → Crystal Archive → Shellbacks → Dormant Engine → Glowfruit → Cobalt Glass → Glassvine | 21 / 21 |
| ashen_steppe | 37 | Silkreed, Spinegrass, Sunstone, Basalt, Rust Iron, Verdigris Copper, Bitterleaf, Shellbacks, Sweetpods, Dormant Engine, Crystal Archive, Glassvine, Glyph Stones, Veilcaps | Shellbacks → Rust Iron → Silkreed → Bitterleaf → Verdigris Copper → Basalt → Dormant Engine → Glassvine → Crystal Archive → Glyph Stones → Veilcaps → Sunstone | 21 / 21 |
| verdant_basin | 41 | Glassvine, Silkreed, Glassrock, Basalt, Cobalt Glass, Verdigris Copper, Veilcaps, Ember Tubers, Reedgrain, Crystal Archive, Dormant Engine, Sunstone, Glyph Stones, Sweetpods | Glassrock → Glassvine → Veilcaps → Verdigris Copper → Cobalt Glass → Basalt → Ember Tubers → Reedgrain → Crystal Archive → Sunstone → Glyph Stones → Dormant Engine → Sweetpods → Silkreed | 22 / 21 |
| verdant_basin | 53 | Silkreed, Spinegrass, Basalt, Sunstone, Cobalt Glass, Rust Iron, Reedgrain, Veilcaps, Shellbacks, Dormant Engine, Glyph Stones, Barkweave, Bitterleaf, Glassvine | Veilcaps → Sunstone → Silkreed → Shellbacks → Rust Iron → Cobalt Glass → Basalt → Spinegrass → Reedgrain → Barkweave → Bitterleaf → Glassvine | 19 / 19 |

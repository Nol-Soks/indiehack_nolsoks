/**
 * Program IDL in camelCase format in order to be used in JS/TS.
 *
 * Note that this is only a type helper and is not the actual IDL. The original
 * IDL can be found at `target/idl/initial_program.json`.
 */
export type InitialProgram = {
  "address": "8FYpMy5djxnmgd1rVpnJibZ1hEkZtoac5uWFGzQa13fL",
  "metadata": {
    "name": "initialProgram",
    "version": "0.1.0",
    "spec": "0.1.0",
    "description": "Created with Anchor"
  },
  "instructions": [
    {
      "name": "routeCreateGoal",
      "discriminator": [
        178,
        130,
        25,
        132,
        129,
        10,
        66,
        117
      ],
      "accounts": [
        {
          "name": "user",
          "writable": true,
          "signer": true
        },
        {
          "name": "userAta",
          "writable": true
        },
        {
          "name": "stakeMint"
        },
        {
          "name": "riskFreeProgram",
          "address": "9hNSJtpbfawuUNR6F13zy3yJZuFJzvwccPZw24uu7YTi"
        },
        {
          "name": "riskyOneProgram",
          "address": "33hVzxEiiWXn43ES3tWSE4kfjLJ6BtmFNU5ZCNtNjeaw"
        },
        {
          "name": "associatedTokenProgram",
          "address": "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL"
        },
        {
          "name": "riskFreeGoal",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  114,
                  105,
                  115,
                  107,
                  95,
                  102,
                  114,
                  101,
                  101,
                  95,
                  103,
                  111,
                  97,
                  108
                ]
              },
              {
                "kind": "account",
                "path": "user"
              },
              {
                "kind": "account",
                "path": "stakeMint"
              }
            ]
          }
        },
        {
          "name": "riskyOneGoal",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  114,
                  105,
                  115,
                  107,
                  121,
                  95,
                  103,
                  111,
                  97,
                  108
                ]
              },
              {
                "kind": "account",
                "path": "user"
              },
              {
                "kind": "account",
                "path": "stakeMint"
              }
            ]
          }
        },
        {
          "name": "riskFreePdaAta",
          "writable": true
        },
        {
          "name": "riskyOnePdaAta",
          "writable": true
        },
        {
          "name": "tokenProgram",
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        },
        {
          "name": "rent",
          "address": "SysvarRent111111111111111111111111111111111"
        }
      ],
      "args": [
        {
          "name": "riskTier",
          "type": {
            "defined": {
              "name": "riskTier"
            }
          }
        },
        {
          "name": "stakeAmount",
          "type": "u64"
        },
        {
          "name": "goalDurationDays",
          "type": "u16"
        }
      ]
    }
  ],
  "accounts": [
    {
      "name": "goalAccountRiskFree",
      "discriminator": [
        222,
        13,
        9,
        112,
        93,
        20,
        90,
        207
      ]
    }
  ],
  "errors": [
    {
      "code": 6000,
      "name": "goalNotExpired",
      "msg": "Goal deadline has not yet been reached."
    },
    {
      "code": 6001,
      "name": "goalAlreadyResolved",
      "msg": "Goal has already been resolved."
    },
    {
      "code": 6002,
      "name": "penaltyLockActive",
      "msg": "Penalty lock is still active. Cannot claim principal yet."
    }
  ],
  "types": [
    {
      "name": "goalAccountRiskFree",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "userKey",
            "type": "pubkey"
          },
          {
            "name": "stakeMint",
            "type": "pubkey"
          },
          {
            "name": "stakedAmount",
            "type": "u64"
          },
          {
            "name": "goalEndTimestamp",
            "type": "i64"
          },
          {
            "name": "unlockTimestamp",
            "type": "i64"
          },
          {
            "name": "isSuccessful",
            "type": "bool"
          },
          {
            "name": "claimed",
            "type": "bool"
          },
          {
            "name": "bump",
            "type": "u8"
          }
        ]
      }
    },
    {
      "name": "riskTier",
      "type": {
        "kind": "enum",
        "variants": [
          {
            "name": "riskFree"
          },
          {
            "name": "highRisk"
          }
        ]
      }
    }
  ]
};

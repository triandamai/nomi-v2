const SHIPPED_BEFORE_RECORDS: &[(&str, &[&str])] = &[
    ("agents/chitchat", &[
        "dbfc2fa60fdce2fc71445b6f06fbd1dfc8110f9bd5c79d549af3725582632801",
    ]),
    ("agents/coding", &[
        "5f9fbe500d20dc9f63478d58a378512292fd440cc63058d7daee5c383c9a86a4",
        "0d46c4e6eee1f04f3ba0aaea9dcfc7487df8d9fc45ccd0332a9629679c781b32",
        "2a16c2029dd78553e1620d75b88f84d012c05faac1934d57f8544dc8cf89d41c",
        "62f279f3147e83da1253cdf51a0d7be02792d49d2b79bfb4a320073eb3bc6cdb",
        "248a2aaefce7e331d247048a40c0f0817648e537cb889e38a45cc38ed704e4e3",
        "e172593432a00e5b1a092e2ab52f37ce96574a2638b43eb7db9f28750d77baca",
        "74cd53ff2d4ab168de6c0c348e61dad1f74290707bfa033795831513617a7c5d",
        "b3926ce1dab12ba4793cacb12259640f4dde3169b39be61a424f1db2e5d17022",
        "6b899fda9761e6fc604ca697926216c9fd92cd3a3f352425dc3855cfea15c9b2",
        "a7ed89784368852805273594b14be5d86cc761aaaec5d0ed8a2d538a76d07986",
    ]),
    ("agents/design", &[
        "4949c0cf1f7546813357c786ecf344a0342588573d823a100366df75859e8006",
        "5b0f95a346fd546168dc9d4d15518351a663aeb608fc87a9407e785d8ca1cd37",
        "0a505fe1c54fbc2c2f9cf297dc5d3ac845e64f1517e6b3db6151a2034cfae1fe",
        "4f841e8fc32ad07de408d0e347dcb2a5762372a2415956e618c399beaa25f4f7",
        "149edba99b37d85e3af9b29079ea243372ad5048d0a30ce8263c62cb6b0d8807",
        "aef386c9c10e5fbe6552d4efcd715f038b35d5c6dff541435cf6a0135e27b378",
    ]),
    ("agents/design-change-rules", &[
        "d98a1f82a8914987d223ef2ddbfd681d581d25d0e38e530bc0c0c1b44407951e",
        "6347b70b688b8315f1e5cc0b7fc251723935ad8af42b3f4f492c6c8ceca7ab0b",
    ]),
    ("agents/design-handoff-rules", &[
        "aa9c5a123cacfb55f2ef7b99e77d08030d1b47451c3b55e77113eaa6305e59c8",
        "a506b426e388e7cd4fd8c8e60f96cb938f663d0af3a63b160efb679664952e21",
        "5df0003b2de742871cf403111449f777bf8a58a82c02e6c7ac45fa3ca67e83a8",
    ]),
    ("agents/design-media-rules", &[
        "7a534adccdf4b744a9cbb0c204a3fe6f878a5c884a83bd8cc16865925cf6e39d",
        "f1e7d05d0afb808072c95e5f817e1a7a75c8feaba2bb855102ce06ccc9838760",
        "a6beeb77b6d2876a6afc413a887f6c0364284720952f66942efbbd337282030c",
    ]),
    ("agents/design-preview-rules", &[
        "d659e6876f304d2d071f05ffb51723d6fde1e1d9d5094f75fb3ae560a041c711",
        "709df88781949fd66d1c66b68867cf533fc2bccefedff04a9f748b1f0396b6b3",
        "8d3ea5e3f7af9bdacc3fad59ef7662a43e42ff444b93a3d0666e5dd3d7f8a451",
        "1795dfea55e43375f80fc95d751a2887589afd4e61e1206253923103648b8432",
        "45b566fecad344c7652e3b814caf65237168e9dfd4a36c15043c3cafda8b825c",
        "b9d1a5f78e47744f8dd4a45b70b78c67d1f1db1af63e5ef23e256b546033f8c3",
    ]),
    ("agents/design-references-rules", &[
        "d722476cf52ec99204ee778d3a72363a46f0662590080d32b43206a7f471e4a9",
        "a969ea483cc250c12926c0dbfce0e56af9762f902cfd105d792d155ac074191f",
        "322b04a885f1519afcffc46fc4c3282af2ac71fdb0d00a4a2523eea97508f2d8",
        "5cc810693731dcac4deb74cf727f877bf591ef6de07e8f15bdc4942d51957153",
        "b9004b3277c846366cd70f77dd090f1a989eabe56e1fb665395e02d48a5f8fb7",
        "e73aa3ea09a3dd932c3cb00210720d414111b378603fdc5c76d1d38e878e9c27",
    ]),
    ("agents/files", &[
        "c717ae04c33a026453a3a18f4aa64dd7298ae159341a2342d386ce866d870658",
    ]),
    ("agents/health", &[
        "93aa5c8771549413e5bca209cdac3a09a7cdccb410c4643e1e515b97964e7f74",
    ]),
    ("agents/inspector", &[
        "0a38cbf4b381b45dc65149a92b50d2b8eba93c42c78fd89b94eb7960be063777",
        "f1f5a2622e2e18de26ae07979ee51bedc87f370156a02ab543b02b3c3d75bdd1",
    ]),
    ("agents/money", &[
        "5bb5d853374155b0bc1846369cd1807a327e8f2ef212d5d948040e49df183927",
    ]),
    ("agents/planning", &[
        "d0e34247f6513497d539cc08774ef7a2cd765a83ca863faa333e8c87b1bb3ab4",
    ]),
    ("agents/planning-app-playbook", &[
        "5eff73e28db84f4861ec8305adf91386297163487ca78bedeeebe2fef224a35f",
        "86a130168d9cfe2120dbe6debbc45aec4a7727e39fb77e80d00c4c8e30afb642",
    ]),
    ("agents/planning-design-discovery", &[
        "608029134763ce2635b6f1d0aa12bf683a3d113fa5fa797198d3a75787511473",
        "0658d992ce180e0338f10cd3be039cf559fc94b796e11f2c58b1e744aea86a89",
    ]),
    ("agents/reminders", &[
        "40038b8927423e234ed6b0fc463c03b88382a8e9b6b97298f0ca4e4c3d8cd5c8",
    ]),
    ("agents/workspace", &[
        "0eb8d2cc3b27b17231ff826ca426d832f7d16393da142075c7b0efa4d4b5f469",
    ]),
    ("core/about-nomi", &[
        "c5b35073371c65e7889230e17666decda21a216bad274fa525ec7af481019566",
    ]),
    ("core/attachment-audio", &[
        "dbf928a79c5f3d6d1dfe59c27c28af0db53e6afecc189dfbbfeaf855dceab219",
    ]),
    ("core/attachment-document", &[
        "aa7ccaa4622068405069578efc1541ec6bcd5042cb098b9dce1d60c2020a59dc",
    ]),
    ("core/attachment-image", &[
        "1d112be87e24b4c04858efbac05035888f1ae4dc9fadcb520b713c7f2a3b3d1d",
    ]),
    ("core/attachment-video", &[
        "3791df3ccb28234b3d3b9bdc2bcd9c785b545a7f049962bc663057baa392f220",
    ]),
    ("core/attachment-voice", &[
        "d4c5871b1182f74f154b468dee48594d4b36ec7a286d9a4af46459840ea8e760",
    ]),
    ("core/background-execution", &[
        "2130e3f6eaf9d284a628763007c4f31ad78145bfa163bec7891ad460285cde20",
    ]),
    ("core/build-first", &[
        "fd1473a6a0105d9a6970c0fa51508a8a4ee43bb5dc091f942744ccfa8101e3e4",
        "b569b19f969ad1689398a1ed534f2275be5756c4021097ca12f41473c2a625fd",
        "0d41a606b41fc2dcec4ee783df33d92110d88a6aba22db4609c96697eb96f6ff",
        "7beceb843f467be1c168bbd2fcc868b8b0ddd3c1f16a977073fa43aef3a61b83",
        "8497d2d7a184f17ca653c1773e8a267036bc1fad17162536c4f5f4231e32cf37",
        "523d161d7bf14f200f3438d83ed28f1d67c86a62222d02db659b68f61b3a2612",
        "db77f0d7b58794c53c6794bf5aff41bd87c2f652fbd466112a56c5d6132e72d3",
        "4c6532b9f9eb11ae35d65121c09aae5bf0de8d2dac452467bd51735317854d8c",
    ]),
    ("core/build-flow-guide", &[
        "e5d0e4d99a85131cf634cb66cd98803073e6d5d72fb23daf8d02bce7470c73e5",
    ]),
    ("core/chat-episode", &[
        "5fb052dc6532bf27379478592939d1b3fefc6d7aaf735ac50bc796afa6bd0dbc",
    ]),
    ("core/chat-file-note", &[
        "75aa1c887de1b86a8df5239e50e830e75a50b4852fc963d9e61a13a7b61e050e",
    ]),
    ("core/design-craft-rules", &[
        "ccf09071b625f8bf1e65f53c28c7a0dd17abb644294c2adb1f0910ab6849e8c1",
    ]),
    ("core/design-critic", &[
        "f6632312b5942cecac39db1cc1ddfdee211795e6ea969246076c2d39ef3a7b89",
        "657ff4d8771aad4ad841e2859d1d7493d6f556592b8a2970c8401f5ef2990324",
        "c2252aac516f1e965de55d47e20706e544ad85caf66033fdb8cb4003a98c036e",
        "12bec31c1b04919e0904b14df01f1b799382cd7a33259770a553b7d868f59e31",
        "5d4ffca19628f295e044ee902121a50bd5a31c0dc42e409d313b5d9db56ff688",
    ]),
    ("core/finish-the-task", &[
        "16613547b4e10f9333e10e6b900b381886a13d6fa7902f523f394a780cc4a12f",
    ]),
    ("core/follow-up-suggestions", &[
        "6e0589c4a09eede91577649507bc72b937866bed3c6a35acffcc71f4a6f33f88",
    ]),
    ("core/intent-classification", &[
        "8dc7cfd33bcc732510b3967ef1a0c0e3ea770d81b33b5d810e3453369390dfcb",
    ]),
    ("core/issue-chat", &[
        "de9740122cb1958d38e95967d60ec3f679b0e022562164a37308ec6a42d01be8",
    ]),
    ("core/long-content-as-md", &[
        "2f579e984e2eb95687a74bdbddacf33796abb669ab9c9e41d28af0f8a537ff54",
    ]),
    ("core/media-flow-guide", &[
        "9260c1be2c6fe13126fd078711ffad58aa69a304a547032c42e499da24f7aa5d",
    ]),
    ("core/member-soul-wrapper", &[
        "e0eb9b0b5dffaa8034a15e3c29e2597df7d9461d29369784c3d64ae1c5b948c4",
    ]),
    ("core/memory-extraction", &[
        "2fbe61b362d05e907b07b9c304929f0c42b3e1c28c43d9e48616dbf9a1acb6bb",
        "516e51dc306756cb0fb0b4126cf8a36c78f452f36afff6a658e02eb77cd8dadd",
    ]),
    ("core/memory-profile", &[
        "43c4bc58cea04f534b606c4a5ef8393b0e5359ec000f9fdea006d58f130b93a4",
    ]),
    ("core/personal-member-template", &[
        "cd6c1386d61fd3c132389e6a875a1dd86c8b12d1800a3f4ccb35267e721ee44f",
    ]),
    ("core/plan-mode", &[
        "4b1c2f68d9999c14645fc056270fcafc9548d9dae58f4798b2d539fbd48ca901",
    ]),
    ("core/reasoning-style", &[
        "64e3887ef84f82e3ec4864822ac925a79ba2b9af9c3a6c1194eea2f007f50fc0",
        "c6a03956fe1d662c656ac4b32f05417134651aa0f990c2b33290a2fa300da512",
    ]),
    ("core/recent-activity", &[
        "4868d212f70f5fd033bbaea2e8d7f36a9b5802220b236c908f17359d386fa0da",
    ]),
    ("core/remixed-member-wrapper", &[
        "bae623909ef96ff877b6e2fdf78e5993d89255db002615d1565165872332dcb9",
    ]),
    ("core/second-look", &[
        "c39bf7892f8a5db1b2ea3374c2c0ec112e8a7aa265cb5c4a9e06a7860e7fcb6d",
        "c024e9b52249adfeebd0b68ae272fad931f785605e91f63260a239f1d95c3633",
        "ff598cd954212a50190d49cd3adb62e8f1e1d5e3a4c079297869e0a2acba5497",
        "480e49987bd0fd485c7a19ae1e47b98ea3f64870ec5ecabd3fd31e8e16e63698",
        "96e49dd38679030326b94ec419daaa9e113c0bd9df3aef2b7c9a60592a0f1d76",
        "8bf60728740aba9bf9d74400dc41b95fbae627dd499eb87e34d5df4575b57163",
        "f126279e185b4f1acdb9aa5cbcc848e74594edcccbce58cbccae41a448832cdd",
        "dbd1f19dc1041e25b457e865045acba95455d28e72124cc3e1f010cdc30886ae",
    ]),
    ("core/session-title", &[
        "8a09591fb50aba39a90e2777935a935f9b36796119730f8cc8d82b02f3bf769d",
    ]),
    ("core/summarize-chat", &[
        "4aede16b3e5b63359f551fb78c1c029d5d81c575eec96960ef7fed93cd121aa6",
    ]),
    ("core/support-widget", &[
        "b43ca07dbb7221b9b174deb90b0644c0c3f0908e501e60eb9b9a6d57af6e8753",
    ]),
    ("core/work-notes", &[
        "66d0052620642b3a2e503758d2483f1f9dde3ec02242426ae0d9551a0c4b3e60",
    ]),
    ("sub-agents/personality", &[
        "7fda54d6a4dd324a4c159929bb284caa2fd56299760129744ba32edda7f33b9f",
    ]),
    ("sub-agents/supervisor", &[
        "81cde89f23a776c2f3863c332efe063dd2b01e2d96270ff5153ca92402d39c61",
    ]),
];

pub fn was_a_default(id: &str, fingerprint: &str) -> bool {
    SHIPPED_BEFORE_RECORDS.iter().any(|(soul, fingerprints)| *soul == id && fingerprints.contains(&fingerprint))
}

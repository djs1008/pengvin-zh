use std::borrow::Cow;
fn exact(s:&str)->Option<&'static str>{Some(match s{
"7th Avenue Garage"=>"第七大道车库",
"Atlantic Court Garage"=>"大西洋庭院车库",
"Mitchel Auto Center"=>"米切尔汽车中心",
"McClane Garage"=>"麦克莱恩车库",
"Store n' Bolt"=>"闪存车库",
"Wyatt Motors"=>"怀亚特汽车行",
"Vela Rota Drive Garage"=>"维拉罗塔路车库",
"Bonita Court Garage"=>"博尼塔庭院车库",
"Domestic Timbers Garage"=>"本地木材厂车库",
"Scuttlebutt Drive Garage"=>"闲话路车库",
"Paradise Garage"=>"天堂车库",
"Caledonia Boulevard Garage"=>"喀里多尼亚大道车库",
"Thompson Court Garage"=>"汤普森庭院车库",
"Shore Court Garage"=>"海岸庭院车库",
"Del Rio Boulevard Garage"=>"德尔里奥大道车库",
"Southside Storage"=>"南区仓储",
"NE 15th Street Garage"=>"东北第十五街车库",
"Port Gellhorn Station Garage"=>"盖尔霍恩港车站车库",
"Pegassi Penthouse"=>"佩嘉西顶层公寓",
"Port Gellhorn Motel Room"=>"盖尔霍恩港汽车旅馆客房",
"Bayside Apartment"=>"海湾公寓",
"Key Lento House"=>"伦托岛住宅",
"Watson Bay House"=>"沃森湾住宅",
"Leonida Keys Trailer"=>"雷奥奈达群岛拖车屋",
"Vice Seven Condo"=>"罪城七号公寓",
"Port Gellhorn Motel Suite"=>"盖尔霍恩港汽车旅馆套房",
"Key Lento Beach House"=>"伦托岛海滨别墅",
"Delights Cabaret"=>"欢愉歌舞厅",
"RASPUTIN's vacation home"=>"拉斯普京的度假屋",
"East Grace House"=>"东格雷斯住宅",
"Gellhorn Motor Lodge"=>"盖尔霍恩汽车旅馆",
"Vice Seven Sky Loft"=>"罪城七号空中阁楼",
"Star Point House"=>"星角住宅",
"Little Cuba Upstairs"=>"小古巴楼上公寓",
"Bump & Grind Coffee"=>"碰杯咖啡馆",
"RON Car Wash - Salton"=>"RON洗车行（索尔顿）",
"Riverbank Waterside Bar"=>"河畔水景酒吧",
"The Rusty Anchor"=>"锈锚酒吧",
"Vice Auto Customs"=>"罪城汽车改装厂",
"The Vault"=>"金库俱乐部",
"Dynamix Fitness"=>"动力健身房",
"247 - Bayside"=>"全天候便利店（海湾店）",
"Electric Boulevard"=>"电光大道",
"Empowered Electronics"=>"能量电子商店",
"Liquor Store"=>"酒类专卖店",
"Peewees - Belville"=>"皮威餐厅（贝尔维尔）",
"Salon Belle"=>"贝尔美容院",
"Sunrise RV Park Trailer"=>"日出房车营地拖车屋",
"Northern Weed Grow"=>"北部大麻种植场",
"June Warehouse"=>"六月仓库",
"Farm Fix Lab"=>"农场维修实验室",
"Palmer Fishing Dock"=>"帕尔默渔码头",
"Westline Warehouse"=>"西线仓库",
"Northwood Sawmill"=>"北林锯木厂",
"Southside buyer (Illegal Goods Store)"=>"南区买家（违禁品商店）",
"Little Haiti buyer (Criminal Front)"=>"小海地买家（掩护商铺）",
"Port Gellhorn buyer (Criminal Front)"=>"盖尔霍恩港买家（掩护商铺）",
"Ambrosia buyer (Criminal Front)"=>"安布罗西亚买家（掩护商铺）",
"Leonida Keys buyer (Criminal Front)"=>"雷奥奈达群岛买家（掩护商铺）",
"Pawn Stash buyer"=>"典当行买家",
"Empire: summary"=>"产业总览",
"Persistence Road Garage"=>"毅力路车库",
"Domestic Timbers"=>"本地木材厂",
"Diablo Roofing"=>"迪亚布洛屋顶公司",
"Pegassi Residences Garage"=>"佩嘉西公寓车库",
"Y Hotel"=>"Y酒店",
"Jason's Keys House"=>"杰森的群岛住宅",
"Port Gellhorn Motel"=>"盖尔霍恩港汽车旅馆",
"Pegassi Residences"=>"佩嘉西公寓",
"South Leonida Real Estate"=>"雷奥奈达南部地产",
"Pegassi Penthouse Gym"=>"佩嘉西顶层健身房",
"Pegassi Residences Pool"=>"佩嘉西公寓泳池",
"Manatee Motel"=>"海牛汽车旅馆",
"La Cascara Motel"=>"拉卡斯卡拉汽车旅馆",
"Watson Bay Safehouse"=>"沃森湾安全屋",
"Parlor Apartments"=>"客厅公寓",
"Dunk's Trailer"=>"邓克的拖车屋",
"Donnie's Trailer"=>"唐尼的拖车屋",
"Haunted Marbelle Hotel"=>"闹鬼的马贝尔酒店",
"Beach Rose Apartments"=>"海滩玫瑰公寓",
"Vice Seven Condominiums"=>"罪城七号公寓",
"Aichi Condominiums"=>"爱知公寓",
"La Perle Trap House"=>"珍珠区毒窝",
"Southside Trap House"=>"南区毒窝",
"Garage (04)"=>"04号车库",
"Garage (11)"=>"11号车库",
"Garage (24)"=>"24号车库",
"Northern Airfield & Hangar"=>"北部机场及机库",
"Panda Key Private Island"=>"熊猫岛私人岛屿",
"Blue-and-yellow macaw"=>"蓝黄金刚鹦鹉",
"Rescue cat"=>"救助猫",
"Labrador"=>"拉布拉多犬",
"Green iguana"=>"绿鬣蜥",
"Bengal tiger"=>"孟加拉虎",
"Black panther"=>"黑豹",
"Florida panther"=>"佛罗里达美洲狮",
"Bobcat"=>"短尾猫",
"Black bear"=>"黑熊",
"Polar bear"=>"北极熊",
"Coyote"=>"郊狼",
"Rare golden fox"=>"稀有金狐",
"Two-headed alligator"=>"双头短吻鳄",
"American alligator"=>"美洲短吻鳄",
"American crocodile"=>"美洲鳄",
"Spectacled caiman"=>"眼镜凯门鳄",
"Burmese python"=>"缅甸蟒",
"Corn snake"=>"玉米蛇",
"King snake"=>"王蛇",
"Snapping turtle"=>"鳄龟",
"Red iguana"=>"红鬣蜥",
"Bedazzled tortoise"=>"宝石陆龟",
"German shepherd"=>"德国牧羊犬",
"Rottweiler"=>"罗威纳犬",
"Doberman"=>"杜宾犬",
"Pit bull"=>"比特犬",
"French bulldog"=>"法国斗牛犬",
"Boxer"=>"拳师犬",
"Chihuahua"=>"吉娃娃",
"Dachshund"=>"腊肠犬",
"Border collie"=>"边境牧羊犬",
"Australian shepherd"=>"澳大利亚牧羊犬",
"Belgian Malinois"=>"比利时马犬",
"Poodle"=>"贵宾犬",
"Yorkshire terrier"=>"约克夏梗",
"Maltese"=>"马尔济斯犬",
"American shorthair"=>"美国短毛猫",
"Scarlet macaw"=>"绯红金刚鹦鹉",
"Cockatoo"=>"凤头鹦鹉",
"Amazon parrot"=>"亚马逊鹦鹉",
"Parakeet"=>"长尾鹦鹉",
"Capuchin monkey"=>"卷尾猴",
"Chimpanzee"=>"黑猩猩",
"Rhesus monkey"=>"恒河猴",
"Peacock"=>"孔雀",
"Flamingo"=>"火烈鸟",
"Barn owl"=>"仓鸮",
"Bald eagle"=>"白头海雕",
"River otter"=>"水獭",
"Raccoon"=>"浣熊",
"Red fox"=>"赤狐",
"Armadillo"=>"犰狳",
"Rabbit"=>"兔子",
"Sofa"=>"沙发",
"Yacht sofa"=>"游艇沙发",
"Wooden chair"=>"木椅",
"Coffee table"=>"茶几",
"Narrow table"=>"窄桌",
"Square table"=>"方桌",
"Side table"=>"边桌",
"Night light set"=>"小夜灯套装",
"Floor lamp"=>"落地灯",
"TV and stand"=>"电视及电视柜",
"Large planter"=>"大花盆",
"Snake plant"=>"虎尾兰",
"King bed"=>"特大双人床",
"Double bed"=>"双人床",
"Wardrobe"=>"衣柜",
"Drawers"=>"抽屉柜",
"Striped rug"=>"条纹地毯",
"Round rug"=>"圆形地毯",
"Sunbed"=>"日光躺椅",
"Hot tub"=>"按摩浴缸",
"Club armchair"=>"会所扶手椅",
"Wicker chair"=>"藤椅",
"Lyre chair"=>"竖琴椅",
"Steel chair"=>"钢椅",
"Rocking chair"=>"摇椅",
"Leather chair"=>"皮椅",
"Gaming chair"=>"电竞椅",
"Woven stool"=>"编织凳",
"Loveseat"=>"双人沙发",
"Deep sofa"=>"深座沙发",
"Modern sofa"=>"现代沙发",
"Reading seat"=>"阅读椅",
"Petal ottoman"=>"花瓣脚凳",
"Hall bench"=>"门厅长椅",
"Wooden bench"=>"木长椅",
"Folding chair"=>"折叠椅",
"Linen table"=>"亚麻桌布餐桌",
"Bistro table"=>"小餐桌",
"Gilded console"=>"镀金玄关桌",
"Cafe table"=>"咖啡桌",
"Carved table"=>"雕花桌",
"Glass table"=>"玻璃桌",
"Round side table"=>"圆形边桌",
"Low table"=>"矮桌",
"Writing desk"=>"写字台",
"Metal desk"=>"金属书桌",
"Corner desk"=>"转角书桌",
"Office chair"=>"办公椅",
"Executive chair"=>"老板椅",
"Office cart"=>"办公推车",
"Filing cabinet"=>"文件柜",
"Paper basket"=>"废纸篓",
"Bookcase"=>"书柜",
"Cube shelves"=>"方格架",
"Bamboo shelves"=>"竹架",
"Metal shelves"=>"金属架",
"Storage rack"=>"置物架",
"Oak shelves"=>"橡木架",
"Drinks cabinet"=>"酒柜",
"Display case"=>"展示柜",
"Twin bed"=>"单人床",
"Low queen bed"=>"低架大床",
"Queen bed"=>"大号双人床",
"Folding bed"=>"折叠床",
"Crib"=>"婴儿床",
"Nightstand"=>"床头柜",
"Vanity table"=>"梳妆台",
"Coat stand"=>"衣帽架",
"Refrigerator"=>"冰箱",
"Mini fridge"=>"迷你冰箱",
"Chest freezer"=>"卧式冰柜",
"Kitchen range"=>"厨房炉灶",
"Portable stovetop"=>"便携炉",
"Microwave"=>"微波炉",
"Toaster"=>"烤面包机",
"Coffee maker"=>"咖啡机",
"Clothes dryer"=>"干衣机",
"Washing machine"=>"洗衣机",
"Indoor bin"=>"室内垃圾桶",
"Recycling bin"=>"回收桶",
"Vacuum cleaner"=>"吸尘器",
"Tower fan"=>"塔扇",
"Pedestal fan"=>"落地扇",
"Floor fan"=>"地板扇",
"Hi-fi speaker"=>"高保真音箱",
"Speaker dock"=>"底座音箱",
"Record player"=>"黑胶唱机",
"Boombox"=>"手提音响",
"Guitar amp"=>"吉他音箱",
"Jukebox"=>"点唱机",
"Arcade cabinet"=>"街机",
"Ping pong table"=>"乒乓球桌",
"Barbecue"=>"烧烤架",
"Smoker"=>"烟熏炉",
"Garden bench"=>"花园长椅",
"Picnic table"=>"野餐桌",
"Wicker table"=>"藤桌",
"Camping chair"=>"露营椅",
"Lawn flamingo"=>"草坪火烈鸟",
"Garden fountain"=>"花园喷泉",
"Slatted lamp"=>"格栅灯",
"Globe lamp"=>"球形灯",
"Table lamp"=>"台灯",
"Ribbed vase"=>"竖纹花瓶",
"Bamboo vase"=>"竹花瓶",
"Book stack"=>"一摞书",
"Fruit bowl"=>"水果碗",
"Flower bouquet"=>"鲜花束",
"Studio drum kit"=>"录音棚架子鼓",
"DJ booth"=>"DJ台",
"Hunting arcade"=>"狩猎街机",
"Checkers table"=>"跳棋桌",
"Conga drum"=>"康加鼓",
"Tabletop arcade"=>"桌面街机",
"Tour amplifier"=>"巡演音箱",
"Bamboo sofa"=>"竹沙发",
"Rattan loveseat"=>"藤编双人沙发",
"Harbor armchair"=>"港湾扶手椅",
"Lagoon armchair"=>"泻湖扶手椅",
"Bay armchair"=>"海湾扶手椅",
"Club chair"=>"会所椅",
"Four-seat sofa"=>"四人沙发",
"Sunset sofa"=>"落日沙发",
"Palm lamp"=>"棕榈灯",
"Tower light"=>"塔灯",
"Uplighter"=>"上照灯",
"Lava lamp"=>"熔岩灯",
"Banker lamp"=>"银行家台灯",
"Salt lamp"=>"盐灯",
"Cube light"=>"方块灯",
"Deck chair"=>"甲板椅",
"Patio chair"=>"露台椅",
"Patio table"=>"露台桌",
"Orchard table"=>"果园桌",
"Barrel table"=>"木桶桌",
"Courtyard bench"=>"庭院长椅",
"Boardwalk bench"=>"栈道长椅",
"Canvas chair"=>"帆布椅",
"River table"=>"河流桌",
"Cocktail table"=>"鸡尾酒桌",
"Hall console"=>"门厅玄关桌",
"Library shelves"=>"图书架",
"Showcase"=>"陈列柜",
"Drawer cabinet"=>"抽屉柜",
"Bamboo rack"=>"竹制置物架",
"Entry bench"=>"玄关长凳",
"Starter desk"=>"基础书桌",
"Manager desk"=>"经理办公桌",
"Drafting table"=>"绘图桌",
"Task chair"=>"工作椅",
"Conference chair"=>"会议椅",
"Swing arm lamp"=>"摇臂灯",
"Archive cabinet"=>"档案柜",
"Water cooler"=>"饮水机",
"Parlor piano"=>"客厅钢琴",
"Piano bench"=>"琴凳",
"Electric keyboard"=>"电子琴",
"Microphone stand"=>"麦克风架",
"Stage speaker"=>"舞台音箱",
"Guitar case"=>"吉他盒",
"Party speaker"=>"派对音箱",
"Mixing desk"=>"调音台",
"Pool table"=>"台球桌",
"Retro arcade"=>"复古街机",
"Game console"=>"游戏机",
"Game controller"=>"游戏手柄",
"Chess set"=>"国际象棋",
"Conspiracy game"=>"阴谋桌游",
"Movie projector"=>"电影放映机",
"Table radio"=>"台式收音机",
"Dog bed"=>"狗窝",
"Pet bed"=>"宠物床",
"Feeding tray"=>"喂食盘",
"Birdcage"=>"鸟笼",
"Tea kettle"=>"烧水壶",
"Cafe machine"=>"商用咖啡机",
"Blender"=>"搅拌机",
"Sandwich press"=>"三明治机",
"Convection oven"=>"热风烤箱",
"Bar fridge"=>"吧台冰箱",
"Kitchen cabinet"=>"橱柜",
"Serving dome"=>"餐盘罩",
"Drying rack"=>"晾衣架",
"Laundry cart"=>"洗衣推车",
"Laundry basket"=>"洗衣篮",
"Plastic drawers"=>"塑料抽屉柜",
"Wet and dry vac"=>"干湿两用吸尘器",
"Portable AC"=>"移动空调",
"Desk fan"=>"台扇",
"Wood workbench"=>"木工台",
"Steel workbench"=>"钢制工作台",
"Tool cabinet"=>"工具柜",
"Tool chest"=>"工具箱",
"Tool cart"=>"工具推车",
"Bench grinder"=>"台式砂轮机",
"Drill press"=>"台钻",
"Toolbox"=>"手提工具箱",
"Lounge jukebox"=>"休息室点唱机",
"Arc lamp"=>"弧形灯",
"Dog bowl"=>"狗碗",
"Chew toy"=>"磨牙玩具",
"Cat toy"=>"逗猫玩具",
"Wicker basket"=>"柳条篮",
"Fire pit"=>"火盆",
"Patio grill"=>"露台烤架",
"Outdoor sink"=>"户外水槽",
"Beach umbrella"=>"沙滩伞",
"Birdbath"=>"鸟浴盆",
"Garden gnome"=>"花园小矮人",
"Wheelbarrow"=>"独轮手推车",
"Misting fan"=>"喷雾风扇",
"Cove dining table"=>"海湾餐桌",
"Cove chair"=>"海湾椅",
"Palms dining table"=>"棕榈餐桌",
"Carved chair"=>"雕花椅",
"Modern table"=>"现代餐桌",
"Modern chair"=>"现代餐椅",
"Counter stool"=>"吧台凳",
"Folding table"=>"折叠桌",
"Ornate double bed"=>"华丽双人床",
"Guest twin bed"=>"客用单人床",
"Guest queen bed"=>"客用大床",
"Bedside table"=>"床边桌",
"Guest dresser"=>"客房斗柜",
"Dressing table"=>"梳妆桌",
"Vanity stool"=>"梳妆凳",
"Clock radio"=>"收音闹钟",
"Notebook computer"=>"笔记本电脑",
"Computer tower"=>"电脑主机",
"LCD monitor"=>"液晶显示器",
"Printer"=>"打印机",
"Vintage telephone"=>"复古电话",
"Globe"=>"地球仪",
"Nautical books"=>"航海书籍",
"Art books"=>"艺术书籍",
"Corner sofa"=>"转角沙发",
"Dockside loveseat"=>"码头双人沙发",
"Gallery chair"=>"画廊椅",
"Porch chair"=>"门廊椅",
"Bay coffee table"=>"海湾茶几",
"Loft coffee table"=>"阁楼茶几",
"Accent table"=>"装饰边桌",
"Grandfather clock"=>"落地钟",
"Art sculpture"=>"艺术雕塑",
"Gallery vase"=>"画廊花瓶",
"Roman urn"=>"罗马陶罐",
"Bud vase"=>"小口花瓶",
"Candle lantern"=>"蜡烛灯笼",
"Bird statue"=>"鸟雕像",
"Print rack"=>"画册架",
"Doghouse"=>"狗屋",
"Garden windmill"=>"花园风车",
"Mushroom ornament"=>"蘑菇摆件",
"Seahorse ornament"=>"海马摆件",
"Soaking tub"=>"泡澡浴缸",
"Vanity sink"=>"洗脸盆",
"Toilet"=>"马桶",
"Bamboo mat"=>"竹垫",
"Bathroom scale"=>"体重秤",
"Globe bar"=>"地球仪酒柜",
"Bar cart"=>"酒水推车",
"Wine rack"=>"葡萄酒架",
"Party keg"=>"派对啤酒桶",
"Painting easel"=>"画架",
"Studio softbox"=>"摄影柔光箱",
"Music stand"=>"乐谱架",
"Garment rack"=>"晾衣架",
"Guitar stand"=>"吉他架",
"Studio gear cart"=>"设备推车",
"Exercise bike"=>"健身单车",
"Power rack"=>"深蹲架",
"Training tire"=>"训练轮胎",
"Yoga mat"=>"瑜伽垫",
"Gym locker"=>"更衣柜",
"Foam chair"=>"泡棉椅",
"Rattan corner seat"=>"藤编转角椅",
"Retro chair"=>"复古椅",
"Barber chair"=>"理发椅",
"Marina loveseat"=>"游艇港双人沙发",
"Parlor bench"=>"客厅长椅",
"Wire shelving"=>"铁丝置物架",
"Linen shelves"=>"布草架",
"Utility cupboard"=>"杂物柜",
"Rolling shelves"=>"移动置物架",
"Magazine rack"=>"杂志架",
"Storage tote"=>"收纳箱",
"Patio heater"=>"露台取暖器",
"Pool daybed"=>"泳池躺床",
"Ice chest"=>"保温冰箱",
"Garden light"=>"花园灯",
"Potting shelves"=>"盆栽架",
"Sprinkler"=>"洒水器",
"Potted yucca"=>"丝兰盆栽",
"ZZ plant"=>"金钱树",
"Majesty palm"=>"帝王棕",
"Money tree"=>"发财树",
"Monstera"=>"龟背竹",
"Hall runner"=>"走廊长毯",
"Artisan rug"=>"手工地毯",
"Flamingo mat"=>"火烈鸟地垫",
"Peacock mat"=>"孔雀地垫",
"Hotel double bed"=>"酒店双人床",
"Suite wardrobe"=>"套房衣柜",
"Marble side table"=>"大理石边桌",
"Hotel cabinet"=>"酒店储物柜",
"Reading lamp"=>"阅读灯",
"Suite armchair"=>"套房扶手椅",
"Terrace chair"=>"平台椅",
"Tree stump table"=>"树桩桌",
"Beach barbecue"=>"沙滩烧烤架",
"Lion statue"=>"狮子雕像",
"Mermaid statue"=>"美人鱼雕像",
"Garden sphere"=>"花园装饰球",
"Ball chair"=>"球形椅",
"Wire table"=>"铁丝桌",
"Club floor lamp"=>"会所落地灯",
"Artisan cabinet"=>"手工柜",
"Lectern"=>"讲台",
"Privacy screen"=>"屏风",
"Dress mannequin"=>"服装人台",
"Vanity floor lamp"=>"梳妆落地灯",
"Roller cart"=>"滑轮推车",
"Massage table"=>"按摩床",
"Diner table"=>"餐馆桌",
"Host stand"=>"迎宾台",
"Ice cream freezer"=>"冰淇淋冷柜",
"Snack dispenser"=>"零食售货机",
"Tray stand"=>"托盘架",
"Dishwasher"=>"洗碗机",
"Pantry cupboard"=>"食品柜",
"Produce rack"=>"果蔬架",
"Storage table"=>"收纳桌",
"Vintage crate"=>"复古木箱",
"Utility sink"=>"清洁水槽",
"Shoe stool"=>"换鞋凳",
"Cleaning cart"=>"清洁推车",
"Suitcase"=>"行李箱",
"Entry mat"=>"进门地垫",
"Peace lily"=>"白掌",
"Croton"=>"变叶木",
"Floor fern"=>"落地蕨",
"Dracaena"=>"龙血树",
"Elephant ear"=>"海芋",
"Variegated ficus"=>"花叶榕",
"Paint table"=>"绘画桌",
"Artist cart"=>"画具推车",
"Studio stool"=>"画室凳",
"Studio tube light"=>"摄影灯管",
"Jazz loveseat"=>"爵士双人沙发",
"Record crate"=>"唱片箱",
"Saxophone stand"=>"萨克斯架",
"Encore table"=>"安可桌",
"Lounge sideboard"=>"休息室边柜",
"Box floor lamp"=>"方形落地灯",
"Museum bench"=>"博物馆长椅",
"Display stand"=>"展台",
"Heirloom cabinet"=>"传家宝柜",
"Mail sorting desk"=>"邮件分拣桌",
"Visitor chair"=>"访客椅",
"Office copier"=>"复印机",
"Paper shredder"=>"碎纸机",
"Archive box"=>"档案箱",
"Surf shop bench"=>"冲浪店长椅",
"Fishing rod rack"=>"鱼竿架",
"Tackle box"=>"渔具箱",
"Fishing net crate"=>"渔网箱",
"Dock storage box"=>"码头储物箱",
"Beach tote"=>"沙滩包",
"Custom shop table"=>"改装店工作台",
"Work light"=>"工作灯",
"Floor jack"=>"卧式千斤顶",
"Air compressor"=>"空压机",
"Parts shelves"=>"零件架",
"Stylist chair"=>"造型椅",
"Hood dryer"=>"罩式吹风机",
"Rolling drawers"=>"移动抽屉柜",
"Brass clothes rail"=>"黄铜挂衣杆",
"Lobby bench"=>"大堂长椅",
"Tattoo chair"=>"纹身椅",
"Block table"=>"方块桌",
"Plastic chair"=>"塑料椅",
"Gumball machine"=>"口香糖机",
"Toy helicopter"=>"玩具直升机",
"Floor cushion"=>"坐垫",
"Minibar"=>"迷你吧台",
"Bellhop cart"=>"行李推车",
"Lobby lamp"=>"大堂灯",
"Welcome console"=>"迎宾边桌",
"Plaza seat"=>"广场座椅",
"Yacht dining table"=>"游艇餐桌",
"Resort lounger"=>"度假躺椅",
"Fan palm"=>"扇叶棕",
"Terrace light"=>"露台灯",
"Tiki statue"=>"提基雕像",
"Potting table"=>"园艺工作台",
"Watering can"=>"浇水壶",
"Potted sunflower"=>"向日葵盆栽",
"Ball topiary"=>"球形绿植",
"Insect ornament"=>"昆虫摆件",
"Garden hose stand"=>"水管架",
"Wheel display"=>"车轮展架",
"Giant teddy bear"=>"巨型泰迪熊",
"Brunch counter"=>"早午餐吧台",
"Waffle iron"=>"华夫饼机",
"Coffee grinder"=>"磨豆机",
"Moka pot"=>"摩卡壶",
"Juicer"=>"榨汁机",
"Bread bin"=>"面包盒",
"Cinema sofa"=>"影院沙发",
"Snack table"=>"零食桌",
"VHS player"=>"VHS录像机",
"Stereo amplifier"=>"立体声功放",
"Lounge rug"=>"休息室地毯",
"Pineapple lamp"=>"菠萝灯",
"Sewing desk"=>"缝纫桌",
"Craft chair"=>"手工椅",
"Magnifying lamp"=>"放大镜灯",
"Wire basket"=>"铁丝篮",
"Wooden bar"=>"木质吧台",
"Beer tap"=>"啤酒龙头",
"Round pub table"=>"酒吧圆桌",
"Backroom seat"=>"内室座椅",
"Spirits display"=>"烈酒展架",
"CEO desk"=>"总裁办公桌",
"Boardroom table"=>"董事会议桌",
"Mail cubbies"=>"邮件格",
"Whiteboard"=>"白板",
"Desk intercom"=>"桌面对讲机",
"Bill counter"=>"点钞机",
"Broadcast desk"=>"播音台",
"Host chair"=>"主持人座椅",
"Desk microphone"=>"桌面麦克风",
"CRT monitor"=>"显像管显示器",
"Flight case"=>"航空箱",
"Team bench"=>"球队长椅",
"Basketball rack"=>"篮球架",
"Wooden bike stand"=>"木制自行车架",
"Football helmet"=>"橄榄球头盔",
"Team trophy"=>"团队奖杯",
"Gym vending machine"=>"健身房售货机",
"Houseboat rug"=>"船屋地毯",
"Oil lamp"=>"油灯",
"Boat ornament"=>"船模摆件",
"Seashell bowl"=>"贝壳碗",
"Wooden alligator"=>"木雕鳄鱼",
"Craft shelves"=>"手工材料架",
"Cabin cabinet"=>"木屋储物柜",
"Weekend queen bed"=>"周末大床",
"Wooden armoire"=>"木衣柜",
"Bedside stand"=>"床边柜",
"Bedroom armchair"=>"卧室扶手椅",
"Rolling bed tray"=>"移动床桌",
"Bathroom shelves"=>"浴室置物架",
"Large bath mat"=>"大号浴垫",
"Folded towel set"=>"折叠毛巾套装",
"Candle set"=>"蜡烛套装",
"Supper table"=>"晚餐桌",
"Tea room loveseat"=>"茶室双人沙发",
"Serving trolley"=>"餐车",
"Teapot"=>"茶壶",
"Cake stand"=>"蛋糕架",
"Jewelry counter"=>"珠宝柜台",
"Gem inspection lamp"=>"宝石鉴定灯",
"Necklace bust"=>"项链展示架",
"Watch stand"=>"手表架",
"Mini drawers"=>"迷你抽屉柜",
"Jumbo clock"=>"巨型时钟",
"Ceramic jug"=>"陶罐",
"Listening loveseat"=>"试听双人沙发",
"VIP lounge table"=>"贵宾休息桌",
"CD rack"=>"CD架",
"Urn lamp"=>"瓶形灯",
"Shag rug"=>"长绒地毯",
"Anthurium"=>"红掌",
"Potted orchid"=>"兰花盆栽",
"Spider plant"=>"吊兰",
"Cast iron plant"=>"一叶兰",
"Bromeliad"=>"凤梨花",
"Chinese evergreen"=>"广东万年青",
"Workshop table"=>"工坊桌",
"Sawhorse"=>"锯木架",
"Table saw"=>"台锯",
"Miter saw"=>"斜切锯",
"Bench vise"=>"台钳",
"Extension cord reel"=>"延长线卷盘",
"Fortune table"=>"占卜桌",
"Pew bench"=>"教堂长椅",
"Parlor lantern"=>"客厅灯笼",
"Crystal ball"=>"水晶球",
"Singing bowl"=>"颂钵",
"Stuffed peacock"=>"孔雀标本",
"Starter sofa"=>"基础沙发",
"Plastic table"=>"塑料桌",
"Plastic cupboard"=>"塑料柜",
"Cylinder lamp"=>"圆柱灯",
"Rubber mat"=>"橡胶垫",
"Shop anvil"=>"铁砧",
"Wheel balancer"=>"车轮平衡机",
"Plasma cutter cart"=>"等离子切割机推车",
"Axle stand"=>"车轴支架",
"Motocross stand"=>"越野摩托支架",
"Motocross helmet"=>"越野摩托头盔",
"Metal prep table"=>"金属备餐桌",
"Steel sink"=>"钢制水槽",
"Commercial grill"=>"商用烤架",
"Deep fryer"=>"油炸锅",
"Hot water urn"=>"热水桶",
"Dish rack"=>"碗碟架",
"Ball return"=>"回球机",
"Bowling ramp"=>"保龄球辅助坡道",
"Bowling pin"=>"保龄球瓶",
"Den armchair"=>"休闲扶手椅",
"Wood desk with drawers"=>"带抽屉木桌",
"Utility shelving"=>"多用途置物架",
"Car book set"=>"汽车书籍套装",
"Model car"=>"汽车模型",
"Folded throw"=>"折叠盖毯",
"Candelabra"=>"多枝烛台",
"Bouillotte lamp"=>"法式烛台灯",
"Cordless drum lamp"=>"无线鼓形灯",
"Vanity ring light"=>"梳妆环形灯",
"Plastic shelving"=>"塑料置物架",
"Step platform"=>"踏台",
"Flatbed cart"=>"平板推车",
"Pressure washer"=>"高压清洗机",
"Mop bucket"=>"拖把桶",
"Plastic basket"=>"塑料篮",
"Bonsai tree"=>"盆景",
"Potted succulent"=>"多肉盆栽",
"Philodendron"=>"喜林芋",
"Potted parsley"=>"欧芹盆栽",
"Roses in a pitcher"=>"瓶插玫瑰",
"Editing desk"=>"剪辑桌",
"Editing chair"=>"剪辑椅",
"Equipment drawers"=>"器材抽屉柜",
"Film camera"=>"胶片摄影机",
"Studio reflector"=>"摄影反光板",
"Makeup case"=>"化妆箱",
"Game night table"=>"游戏夜桌",
"Game night chair"=>"游戏夜椅",
"Cronyism board game"=>"裙带关系桌游",
"Party game mat"=>"派对游戏垫",
"Candy bowl"=>"糖果碗",
"Brass floor lamp"=>"黄铜落地灯",
"Carved console table"=>"雕花玄关桌",
"Tufted listening chair"=>"拉扣试听椅",
"Audio control box"=>"音响控制盒",
"Cassette boombox"=>"卡带收录机",
"Tape recorder"=>"录音机",
"Bake sale table"=>"烘焙义卖桌",
"Cash register"=>"收银机",
"Pastry display"=>"糕点展柜",
"Bread basket"=>"面包篮",
"Cake dome"=>"蛋糕罩",
"Coffee carafe"=>"咖啡壶",
"Library bookcase"=>"图书馆书柜",
"Library armchair"=>"图书馆扶手椅",
"Library side table"=>"图书馆边桌",
"Swing reading lamp"=>"摇臂阅读灯",
"Architecture books"=>"建筑书籍",
"Card index"=>"索引卡盒",
"Wine tasting table"=>"品酒桌",
"Cellar chair"=>"酒窖椅",
"Wine bottle set"=>"葡萄酒瓶套装",
"Sangria pitcher"=>"桑格利亚酒壶",
"Dinner candlestick"=>"餐桌烛台",
"Terrarium console"=>"饲养箱底柜",
"Reptile terrarium"=>"爬宠饲养箱",
"Snake enclosure rack"=>"蛇箱架",
"Round wire cage"=>"圆形铁笼",
"Pet crate"=>"宠物箱",
"Airport lounge bench"=>"候机长椅",
"Terminal coffee table"=>"航站楼茶几",
"Lounge magazine stand"=>"候机室杂志架",
"Airport luggage cart"=>"机场行李车",
"Travel case"=>"旅行箱",
"Travel guides"=>"旅行指南",
"Studio headphones"=>"录音棚耳机",
"Cellar bottle rack"=>"酒窖酒架",
"Upright arcade"=>"立式街机",
"Arcade stool"=>"街机凳",
"Soda machine"=>"汽水机",
"Candy counter display"=>"糖果展柜",
"Prize showcase"=>"奖品展柜",
"Prize teddy"=>"泰迪熊奖品",
"Recovery bed"=>"康复床",
"Clinic cart"=>"医疗推车",
"Waiting room chair"=>"候诊椅",
"Bedside monitor"=>"床边监护仪",
"Clinic supply bin"=>"医疗用品箱",
"Clinic scale"=>"医用体重秤",
"Night shift desk"=>"夜班办公桌",
"Overtime chair"=>"加班椅",
"Archive drawers"=>"档案抽屉柜",
"Fax machine"=>"传真机",
"Shift coat rack"=>"值班室衣帽架",
"Coffee vending machine"=>"咖啡售货机",
"Sunroom loveseat"=>"阳光房双人沙发",
"Wicker lounge chair"=>"藤编躺椅",
"Sunroom coffee table"=>"阳光房茶几",
"Sunroom floor lamp"=>"阳光房落地灯",
"Garden bird ornament"=>"花园鸟摆件",
"Sunroom fan"=>"阳光房风扇",
"Small bedside table"=>"小床边桌",
"Box shade lamp"=>"方罩灯",
"Bedside radio"=>"床头收音机",
"Throw cushion"=>"抱枕",
"Wicker catchall"=>"藤编杂物篮",
"Self-care books"=>"自我关怀书籍",
"Student desk"=>"学生书桌",
"Study chair"=>"学习椅",
"Study lamp"=>"学习灯",
"Letter tray"=>"信件盘",
"Student laptop"=>"学生笔记本电脑",
"Desk wastebasket"=>"桌边废纸篓",
"Countertop microwave"=>"台式微波炉",
"Espresso machine"=>"意式咖啡机",
"Manual citrus press"=>"手动榨橙器",
"Six coffee mugs"=>"六只咖啡杯",
"Paper towel roll"=>"厨房纸卷",
"Two-seat dining table"=>"双人餐桌",
"Wood dining chair"=>"木餐椅",
"Wood serving tray"=>"木托盘",
"Nesting bowls"=>"套碗",
"Condiment caddy"=>"调味瓶架",
"Dinner candle"=>"晚餐蜡烛",
"Rolling media drawers"=>"移动影音抽屉柜",
"Retro antenna TV"=>"复古天线电视",
"Tower speaker"=>"落地音箱",
"DVD player"=>"DVD播放机",
"DVD collection"=>"DVD套装",
"Cushioned movie chair"=>"软垫观影椅",
"Cutting board"=>"砧板",
"Kitchen knife block"=>"厨刀架",
"Herb jar"=>"香草罐",
"Frying pan"=>"煎锅",
"Dinner plate stack"=>"餐盘叠",
"Cooking utensil crock"=>"厨具筒",
"Bedroom chest of drawers"=>"卧室斗柜",
"Clothes hamper"=>"脏衣篮",
"Closet organizer tray"=>"衣柜收纳盘",
"Shoe box"=>"鞋盒",
"Dressing chair"=>"更衣椅",
"Practice stool"=>"练习凳",
"Acoustic guitar"=>"木吉他",
"Recording microphone"=>"录音麦克风",
"Practice keyboard"=>"练习键盘琴",
"Garment bag"=>"防尘衣袋",
"Electric guitar"=>"电吉他",
"Practice headphones"=>"练习耳机",
"Courtside armchair"=>"场边扶手椅",
"Trophy console"=>"奖杯陈列台",
"Golf bag"=>"高尔夫球包",
"Empty display case"=>"空展示柜",
"Signed football"=>"签名橄榄球",
"Championship trophy"=>"冠军奖杯",
"Bathroom stool"=>"浴室凳",
"Rolled bath towel"=>"卷起的浴巾",
"Tissue box"=>"纸巾盒",
"Hand soap bottle"=>"洗手液瓶",
"Guest toiletries"=>"客用洗漱品",
"Spare toilet rolls"=>"备用卫生纸",
"My Vehicles"=>"我的车辆",
"Next vehicle"=>"下一辆",
"Previous vehicle"=>"上一辆",
"Review removal"=>"确认移除",
"Remove permanently"=>"永久移除",
"Keep vehicle"=>"保留车辆",
"Refresh parked list"=>"刷新停车列表",
"Garage"=>"车库",
"Garages"=>"车库",
"No charge"=>"免费",
"Checking your garage."=>"正在检查车库。",
"No eligible parked vehicles found."=>"未找到符合条件的停放车辆。",
"Parked list refreshed."=>"已刷新停车列表。",
"Vehicle kept."=>"已保留车辆。",
"Vehicle removed. No refund."=>"车辆已移除，不予退款。",
"bench vice and grinder"=>"台钳和砂轮机",
"customize"=>"自定义",
"garage poster"=>"车库海报",
"steel shelf"=>"钢制货架",
"tool cabinet"=>"工具柜",
"Services"=>"服务",
"AVAILABLE"=>"可用余额",
"Previous"=>"上一页",
"Next"=>"下一页",
"For sale"=>"待售",
"Owned"=>"已拥有",
"Locked"=>"未解锁",
"50 more bays"=>"增加50个车位",
"53 lb kettlebell"=>"53磅壶铃",
"TV"=>"电视",
"VIP tables"=>"贵宾桌",
"accessory bundles"=>"配件套装",
"bench press"=>"卧推架",
"bigger stockroom"=>"扩建库房",
"breakfast specials"=>"特惠早餐",
"bridal packages"=>"新娘套餐",
"bulk supplier"=>"批发供应商",
"butler"=>"管家",
"catering orders"=>"餐饮订单",
"champagne room"=>"香槟包间",
"coffee refills"=>"咖啡续杯",
"cold storage"=>"冷库",
"cook"=>"厨师",
"detailing service"=>"汽车精洗服务",
"fridge"=>"冰箱",
"group classes"=>"团体课程",
"guest DJs"=>"特邀DJ",
"hair care products"=>"护发用品",
"happy hour"=>"欢乐时光",
"home installation"=>"上门安装",
"housekeeper"=>"家政人员",
"kettlebell"=>"壶铃",
"live music nights"=>"现场音乐之夜",
"longer opening hours"=>"延长营业时间",
"lunch specials"=>"特惠午餐",
"personal training"=>"私人教练",
"premium product"=>"高级产品",
"repair contracts"=>"维修合同",
"room service"=>"客房服务",
"rugs and plants"=>"地毯和绿植",
"seafood kitchen"=>"海鲜厨房",
"second lift"=>"第二台举升机",
"second stage"=>"第二座舞台",
"second wash bay"=>"第二个洗车位",
"snack machine"=>"零食售货机",
"special orders"=>"特殊订单",
"terrace seating"=>"露台座位",
"trade-ins"=>"以旧换新",
"treadmill"=>"跑步机",
"upgrades"=>"升级",
"wait or follow"=>"等待或跟随",
"wardrobe"=>"衣柜",
"make Southside Storage your main home"=>"将南区仓储设为主要住所",
"make Ambrosia buyer (Criminal Front) your main home"=>"将安布罗西亚买家（掩护商铺）设为主要住所",
"make Southside Trap House your main home"=>"将南区毒窝设为主要住所",
"make South Leonida Real Estate your main home"=>"将雷奥奈达南部地产设为主要住所",
"make Electric Boulevard your main home"=>"将电光大道设为主要住所",
"make RON Car Wash - Salton your main home"=>"将RON洗车行（索尔顿）设为主要住所",
"make Parlor Apartments your main home"=>"将客厅公寓设为主要住所",
"make Garage (04) your main home"=>"将04号车库设为主要住所",
"make Little Haiti buyer (Criminal Front) your main home"=>"将小海地买家（掩护商铺）设为主要住所",
"make Key Lento Beach House your main home"=>"将伦托岛海滨别墅设为主要住所",
"make Pawn Stash buyer your main home"=>"将典当行买家设为主要住所",
"make Pegassi Penthouse your main home"=>"将佩嘉西顶层公寓设为主要住所",
"make Port Gellhorn buyer (Criminal Front) your main home"=>"将盖尔霍恩港买家（掩护商铺）设为主要住所",
"make Salon Belle your main home"=>"将贝尔美容院设为主要住所",
"make Little Cuba Upstairs your main home"=>"将小古巴楼上公寓设为主要住所",
"make 247 - Bayside your main home"=>"将全天候便利店（海湾店）设为主要住所",
"make Northwood Sawmill your main home"=>"将北林锯木厂设为主要住所",
"make Vice Seven Condominiums your main home"=>"将罪城七号公寓设为主要住所",
"make Riverbank Waterside Bar your main home"=>"将河畔水景酒吧设为主要住所",
"make Thompson Court Garage your main home"=>"将汤普森庭院车库设为主要住所",
"make Paradise Garage your main home"=>"将天堂车库设为主要住所",
"make Leonida Keys buyer (Criminal Front) your main home"=>"将雷奥奈达群岛买家（掩护商铺）设为主要住所",
"make Jason's Keys House your main home"=>"将杰森的群岛住宅设为主要住所",
"make Key Lento House your main home"=>"将伦托岛住宅设为主要住所",
"make Manatee Motel your main home"=>"将海牛汽车旅馆设为主要住所",
"make Domestic Timbers Garage your main home"=>"将本地木材厂车库设为主要住所",
"make Delights Cabaret your main home"=>"将欢愉歌舞厅设为主要住所",
"make East Grace House your main home"=>"将东格雷斯住宅设为主要住所",
"make Wyatt Motors your main home"=>"将怀亚特汽车行设为主要住所",
"make Dynamix Fitness your main home"=>"将动力健身房设为主要住所",
"make Pegassi Residences your main home"=>"将佩嘉西公寓设为主要住所",
"make Shore Court Garage your main home"=>"将海岸庭院车库设为主要住所",
"make 7th Avenue Garage your main home"=>"将第七大道车库设为主要住所",
"make Persistence Road Garage your main home"=>"将毅力路车库设为主要住所",
"make June Warehouse your main home"=>"将六月仓库设为主要住所",
"make Domestic Timbers your main home"=>"将本地木材厂设为主要住所",
"make Diablo Roofing your main home"=>"将迪亚布洛屋顶公司设为主要住所",
"make Liquor Store your main home"=>"将酒类专卖店设为主要住所",
"make Peewees - Belville your main home"=>"将皮威餐厅（贝尔维尔）设为主要住所",
"make Pegassi Residences Pool your main home"=>"将佩嘉西公寓泳池设为主要住所",
"make McClane Garage your main home"=>"将麦克莱恩车库设为主要住所",
"make Vice Auto Customs your main home"=>"将罪城汽车改装厂设为主要住所",
"make Sunrise RV Park Trailer your main home"=>"将日出房车营地拖车屋设为主要住所",
"make Empowered Electronics your main home"=>"将能量电子商店设为主要住所",
"make Port Gellhorn Motel Suite your main home"=>"将盖尔霍恩港汽车旅馆套房设为主要住所",
"make Pegassi Penthouse Gym your main home"=>"将佩嘉西顶层健身房设为主要住所",
"make Del Rio Boulevard Garage your main home"=>"将德尔里奥大道车库设为主要住所",
"make Watson Bay House your main home"=>"将沃森湾住宅设为主要住所",
"make Northern Airfield & Hangar your main home"=>"将北部机场及机库设为主要住所",
"make Pegassi Residences Garage your main home"=>"将佩嘉西公寓车库设为主要住所",
"make Beach Rose Apartments your main home"=>"将海滩玫瑰公寓设为主要住所",
"make Bump & Grind Coffee your main home"=>"将碰杯咖啡馆设为主要住所",
"make Southside buyer (Illegal Goods Store) your main home"=>"将南区买家（违禁品商店）设为主要住所",
"make Donnie's Trailer your main home"=>"将唐尼的拖车屋设为主要住所",
"make Vela Rota Drive Garage your main home"=>"将维拉罗塔路车库设为主要住所",
"make Garage (11) your main home"=>"将11号车库设为主要住所",
"make Y Hotel your main home"=>"将Y酒店设为主要住所",
"make Gellhorn Motor Lodge your main home"=>"将盖尔霍恩汽车旅馆设为主要住所",
"make NE 15th Street Garage your main home"=>"将东北第十五街车库设为主要住所",
"make Star Point House your main home"=>"将星角住宅设为主要住所",
"make Panda Key Private Island your main home"=>"将熊猫岛私人岛屿设为主要住所",
"make Northern Weed Grow your main home"=>"将北部大麻种植场设为主要住所",
"make Scuttlebutt Drive Garage your main home"=>"将闲话路车库设为主要住所",
"make Aichi Condominiums your main home"=>"将爱知公寓设为主要住所",
"make Mitchel Auto Center your main home"=>"将米切尔汽车中心设为主要住所",
"make Farm Fix Lab your main home"=>"将农场维修实验室设为主要住所",
"make Watson Bay Safehouse your main home"=>"将沃森湾安全屋设为主要住所",
"make Haunted Marbelle Hotel your main home"=>"将闹鬼的马贝尔酒店设为主要住所",
"make Caledonia Boulevard Garage your main home"=>"将喀里多尼亚大道车库设为主要住所",
"make Palmer Fishing Dock your main home"=>"将帕尔默渔码头设为主要住所",
"make Westline Warehouse your main home"=>"将西线仓库设为主要住所",
"make Bonita Court Garage your main home"=>"将博尼塔庭院车库设为主要住所",
"make Atlantic Court Garage your main home"=>"将大西洋庭院车库设为主要住所",
"make Vice Seven Sky Loft your main home"=>"将罪城七号空中阁楼设为主要住所",
"make The Vault your main home"=>"将金库俱乐部设为主要住所",
"make RASPUTIN's vacation home your main home"=>"将拉斯普京的度假屋设为主要住所",
"make Port Gellhorn Station Garage your main home"=>"将盖尔霍恩港车站车库设为主要住所",
"make Port Gellhorn Motel your main home"=>"将盖尔霍恩港汽车旅馆设为主要住所",
"make Vice Seven Condo your main home"=>"将罪城七号公寓设为主要住所",
"make The Rusty Anchor your main home"=>"将锈锚酒吧设为主要住所",
"make La Cascara Motel your main home"=>"将拉卡斯卡拉汽车旅馆设为主要住所",
"make La Perle Trap House your main home"=>"将珍珠区毒窝设为主要住所",
"make Dunk's Trailer your main home"=>"将邓克的拖车屋设为主要住所",
"make Leonida Keys Trailer your main home"=>"将雷奥奈达群岛拖车屋设为主要住所",
"make Empire: summary your main home"=>"将产业总览设为主要住所",
"make Port Gellhorn Motel Room your main home"=>"将盖尔霍恩港汽车旅馆客房设为主要住所",
"make Store n' Bolt your main home"=>"将闪存车库设为主要住所",
"make Bayside Apartment your main home"=>"将海湾公寓设为主要住所",
"make Garage (24) your main home"=>"将24号车库设为主要住所",

"We make house calls. In reverse."=>"我们提供上门服务——反过来那种。",
"Dress to kill."=>"盛装以赴，致命一击。",
"Book a chauffeur or helicopter, get PandaMed Platinum cover, or call the arms dealer for weapons and luxury clothing."=>"预订专车或直升机、购买 PandaMed 白金医疗保障，或呼叫武器商人选购军火与奢华服饰。",
"Your driver is discreet."=>"司机嘴很严。",
"Clean papers, unclear history."=>"手续齐全，来路不明。",
"Light, quick, forgettable."=>"轻巧、迅捷、过目即忘。",
"Nobody looks twice at a van."=>"没人会多看厢式货车一眼。",
"The sea keeps no records."=>"大海不留任何记录。",
"Airspace by arrangement."=>"空域可提前打点。",
"Flight plans are optional."=>"飞行计划纯属选填。",
"Roller doors. No questions."=>"卷帘门一拉，啥也不问。",
"The neighbours do not ask questions."=>"邻居从不多嘴。",
"Every one of them legitimate."=>"每一家都是正经生意。",
"The less said, the better."=>"少说为妙。",
"They do not discuss their work."=>"他们从不谈论工作。",
"Strictly donations."=>"纯属自愿捐赠。",
"Upper homes. House-trained."=>"高档住宅专属，已训导。",
"Any home. Ask the cat."=>"任意住宅皆可，看猫心情。",
"Any home. Loyalty included."=>"任意住宅皆可，自带忠诚。",
"Upper homes. Mind the gossip."=>"高档住宅专属，小心长舌。",
"Upper homes. Cold-blooded."=>"高档住宅专属，冷血伙伴。",
"Upper homes. Unusual guests."=>"高档住宅专属，罕见稀客。",
"Available on request."=>"按需供应。",
"Edit furniture"=>"编辑家具",
"Cats and dogs for every home. Other pets need an upper or luxury home. Choose a pet, then choose its home."=>"猫狗适用于所有住宅，其他宠物需要高档或豪宅。先选择宠物，再选择入住住宅。",
"Find the airfield under Garages. Hold Y at the door of a home you own to go in."=>"机场机库位于“车库”分类下。在已拥有住宅门口长按 △ 即可进入。",
"Own a business to open the Drugs tab. BuckMe pays daily. Hold Y at a storefront to collect early, or buy PandaMart itself."=>"拥有生意后可解锁“毒品”标签页。BuckMe 每日打款，在店门口长按 △ 可提前收款，也可直接收购 PandaMart。",
"Operations make stock as game time passes. Load it at the door and sell it to a buyer."=>"据点会随游戏时间生产存货。在门口装货并运送给买家即可出售。",
"Arrangements with the police, paid by the job. Some prices depend on your wanted level or the distance to your map marker."=>"与警方私下打点，按次收费。部分价格取决于你的通缉星级或与地图标记的距离。",
"Hire up to three bodyguards for your personal protection."=>"最多可雇佣三名保镖为你提供贴身保护。",
"Clear wanted level"=>"消除通缉星级",
"Police look away"=>"警方睁只眼闭只眼",
"Clear the road"=>"清空道路",
"Not wanted"=>"未被通缉",
"Wanted"=>"通缉中",
"Not now"=>"暂不可用",
"No marker"=>"未设导航点",
"Too close"=>"距离太近",
"Active"=>"生效中",
"Loading"=>"加载中",
"You are not wanted."=>"你当前未被通缉。",
"Not during a mission."=>"任务进行期间不可用。",
"Clear your wanted level first."=>"请先消除当前通缉星级。",
"The road is already clear: the police ignore you."=>"道路已清空，警方当前不会理会你。",
"The police are already looking away."=>"警方当前已经在睁只眼闭只眼。",
"Set a waypoint on the map first."=>"请先在地图上设置导航点。",
"Bodyguards: wait or follow"=>"保镖：原地待命或跟随",
"Doorman"=>"门卫",
"doorman"=>"门卫",
"Security detail"=>"安保小队",
"security detail"=>"安保小队",
"Private contractor"=>"私人武装承包商",
"private contractor"=>"私人武装承包商",
"Follow me"=>"跟随我",
"Wait here"=>"原地待命",
"A doorman, armed with a pistol. He follows you on foot, rides in your car and fights anyone who attacks you, without being asked."=>"配备手枪的门卫。会步行跟随你、与你同乘载具，并在你遇袭时主动反击。",
"A security detail, armed with a submachine gun, with half again a doorman's health. He follows you, rides in your car and fights anyone who attacks you, without being asked."=>"配备冲锋枪的安保人员，生命值是门卫的 1.5 倍。会步行跟随、同乘载具并在遇袭时主动反击。",
"A private contractor, armed with a carbine rifle, with two and a half times a doorman's health. He follows you, rides in your car and fights anyone who attacks you, without being asked."=>"配备卡宾步枪的私人武装承包商，生命值是门卫的 2.5 倍。会步行跟随、同乘载具并在遇袭时主动反击。",
"Chauffeur"=>"专车司机",
"Helicopter pickup"=>"直升机接送",
"Medical cover"=>"医疗保障",
"Call dealer"=>"呼叫武器商人",
"Dismiss dealer"=>"遣散武器商人",
"Ride in progress"=>"接送进行中",
"Call valet"=>"呼叫代客泊车",
"The private collection comes to you. Firearms, ammunition, tailored separates and luxury watches. Meet the armored truck on foot. Hold Y by the cab to browse. Pay only for what you take."=>"私人珍藏送货上门：枪械、弹药、定制服饰与奢华腕表。请步行前往装甲卡车，在驾驶室旁长按 △ 浏览，按件付费。",
"Buy another"=>"再买一辆",
"Unavailable"=>"不可用",
"In place"=>"已到位",
"Installed"=>"已安装",
"Hired"=>"已雇佣",
"Paying"=>"付款中",
"Hangar required"=>"需要机库",
"Request aircraft"=>"呼叫飞行器",
"Aircraft"=>"飞行器",
"Upgrades"=>"升级项目",
"Customize"=>"自定义改装",
"Parking lot"=>"停车场",
"Parking lot: 50 more bays"=>"停车场：扩建 50 个车位",
"View parked vehicles"=>"查看停放车辆",
"Your stash is here"=>"你的储物点在此",
"Make it your main home"=>"设为主住宅",
"Main home"=>"主住宅",
"Buy island"=>"购买岛屿",
"Mark helipad"=>"标记停机坪",
"Mark landing"=>"标记登岛点",
"Sell all stock (-20%)"=>"一键出售全部存货（-20%）",
"Yakuruna yacht"=>"亚库鲁纳游艇",
"Dibnah yacht"=>"迪布纳游艇",
"Crew"=>"船员",
"crew"=>"船员",
"Deck"=>"甲板",
"deck"=>"甲板",
"Deckhand"=>"水手",
"deckhand"=>"水手",
"Bartender"=>"调酒师",
"bartender"=>"调酒师",
"Steward"=>"服务员",
"steward"=>"服务员",
"Sun deck"=>"阳光甲板",
"sun deck"=>"阳光甲板",
"Dining table"=>"餐桌",
"dining table"=>"餐桌",
"Lounge table"=>"休息区茶几",
"lounge table"=>"休息区茶几",
"Sunbeds for the decks."=>"为甲板添置日光浴躺椅。",
"A dining table on the after deck."=>"在船尾甲板添置一张餐桌。",
"A low table for the lounge seats."=>"为休息区座椅添置一张矮茶几。",
"Owner's terrace"=>"船主露台",
"owner's terrace"=>"船主露台",
"Sun deck gym"=>"阳光甲板健身房",
"sun deck gym"=>"阳光甲板健身房",
"Private Security"=>"私人安保",
"private security"=>"私人安保",
"Party Boat"=>"派对邮轮",
"party boat"=>"派对邮轮",
"Cash Stashes"=>"现金藏匿点",
"cash stashes"=>"现金藏匿点",
"Under way"=>"航行中",
"Skip to arrival"=>"跳过航程直接抵达",
"Sail to waypoint"=>"驶向导航点",
"Set a new course"=>"设定新航线",
"South of Fisher Island"=>"费舍尔岛以南",
"The open sea"=>"公海",
"East of Fisher Island"=>"费舍尔岛以东",
"Off Dalton Island"=>"道尔顿岛外海",
"Off the Keys"=>"群岛外海",
"Port Vice City harbour"=>"罪恶都市港",
"your waypoint"=>"你的导航点",
"Fridge"=>"冰箱",
"Shower"=>"淋浴间",
"shower"=>"淋浴间",
"Kettlebell"=>"壶铃",
"Treadmill"=>"跑步机",
"Bench press"=>"卧推架",
"Snack machine"=>"零食贩卖机",
"tv"=>"电视",
"Rugs and plants"=>"地毯与绿植",
"Steel shelf"=>"钢制货架",
"Bench vice and grinder"=>"台钳与砂轮机",
"Housekeeper"=>"管家",
"Cook"=>"厨师",
"Butler"=>"男管家",
"Garage poster"=>"车库海报",
"Room service"=>"客房服务",
"A TV on a stand."=>"一台带底座的电视。",
"A wardrobe for the bedroom."=>"卧室衣柜。",
"Rugs and plants for the rooms. No charge."=>"为房间添置地毯和绿植，免费。",
"A poster above the shelf corner. No charge."=>"货架角落上方的一张海报，免费。",
"A treadmill. Press Y at it to run."=>"一台跑步机。在旁边按 △ 开始跑步。",
"A weight bench with a barbell. Press Y at it to bench press."=>"带杠铃的卧推架。在旁边按 △ 开始卧推。",
"A 35 lb kettlebell. Press Y at it for the game's kettlebell swings."=>"35 磅壶铃。在旁边按 △ 锻炼壶铃摇摆。",
"A 53 lb kettlebell beside the first. Press Y at it for heavier swings."=>"放在一旁的 53 磅大号壶铃，可进行更大重量训练。",
"The gym's WORK BAR machine, with the game's own menu."=>"健身房同款能量棒贩卖机，使用游戏原生菜单。",
"A five-level steel shelf in the corner. Clears the boxes and loose toolboxes."=>"角落里的五层钢制货架，可整理杂乱的纸箱和工具箱。",
"A red tool cabinet with a socket set, a tool board with hand tools, and a trolley jack."=>"红色工具柜，附带套筒组、工具板和卧式千斤顶。",
"A vice and a bench grinder on the workbench."=>"工作台上的台钳与砂轮机。",
"The driver leaves the conversation to you. Set a waypoint, then call from the roadside. Hold Y by the car to get in."=>"司机绝不多嘴。请先在地图设置导航点，在路边呼叫专车，车辆抵达后在车旁长按 △ 上车。",
"A shorter trip, weather permitting. Set a waypoint at least 100 m away. Call from open ground. Hold Y within 15 m after landing."=>"天气允许时可享受更快捷的空中出行。请设置至少 100 米外的导航点，在开阔地带呼叫，降落后 15 米内长按 △ 登机。",
"Call chauffeur"=>"呼叫专车司机",
"Call helicopter"=>"呼叫直升机",
"Cancel ride"=>"取消接送",
"Set a new waypoint on the map."=>"请在地图上设置新的导航点。",
"Set a waypoint at least 50 m away."=>"请设置至少 50 米外的导航点。",
"Hold Y   Ride to your waypoint"=>"按住 △   前往你的导航点",
"The private collection comes to you. Firearms, ammunition, tailored separates and luxury watches. Meet the armored truck on foot. Hold Y by the cab to browse. Pay only for what you buy."=>"私人珍藏送货上门：枪械、弹药、定制服饰与奢华腕表。请步行前往装甲卡车，在驾驶室旁长按 △ 浏览，按件付费。",
"Call the dealer from the roadside on foot."=>"请在路边步行状态下呼叫武器商人。",
"Hold Y   Shop with dealer"=>"按住 △   与武器商人交易",
"Call again from the roadside."=>"请在路边重新呼叫。",
"Stand on foot at the Northern Airfield map icon to request this aircraft."=>"请步行前往地图上的北方机场图标处呼叫此飞行器。",
"A furnished home with a pool and a fenced yard. Hold Y at the front door to enter. Customize it or make it your main home. No garage spaces included."=>"带泳池与围栏庭院的精装住宅。在前门长按 △ 进入，可自定义布置或设为主住宅。不含车库车位。",
"A house on Grace Ave in Belville. Hold Y at the front door to enter. No garage spaces included."=>"位于贝尔维尔格雷斯大道的住宅。在前门长按 △ 进入。不含车库车位。",
"A motel room in Port Gellhorn. Hold Y at the door to enter. Room service is available under Customize."=>"盖尔霍恩港的一间汽车旅馆房间。在门口长按 △ 进入，可在“自定义改装”中开通客房服务。",
"A waterfront home on the west coast. Hold Y at the front doors to go inside."=>"西海岸海景住宅。在前门长按 △ 进入室内。",
"Take the courtyard stairs to the south apartment. Hold Y at the upstairs door to enter."=>"沿庭院楼梯前往南侧公寓，在楼上门口长按 △ 进入。",
"An upper-floor lounge converted into a home. Hold Y at the street pickup west of the tower to go up."=>"由高层酒廊改造而成的住宅。在大楼西侧街边乘车点长按 △ 上楼。",
"A home with its own map blip. Hold Y at its door to go in."=>"带有专属地图标记的住宅。在门口长按 △ 进入。",
"You own one of these."=>"你已拥有 1 辆此车型。",
"Opens when you own a business."=>"拥有任意一家商铺后解锁。",
"For sale to business owners"=>"仅限商铺业主购买",
"This home is yours."=>"这处住宅归你所有。",
"This garage is yours."=>"这处车库归你所有。",
"This business is yours."=>"这家商铺归你所有。",
"This property is yours."=>"这处房产归你所有。",
"At home"=>"在家中",
"Pending"=>"等待中",
"On Panda Key, Call valet recalls your empty active boat to the dock for free if available. Otherwise choose Request in My Vehicles."=>"在熊猫岛上，若当前船只空闲，“呼叫代客泊车”可免费将其召回码头；否则请在“我的载具”中选择呼叫。",
"Wait in the mansion hall for the couriers."=>"请在豪宅大厅等待信使送达。",
"Couriers bring 80% of stock value to your vault."=>"信使会将存货价值的 80% 送入你的金库。",
"Assembly included."=>"含上门组装。",
"Some rearranging required."=>"可能需要挪挪位置。",
"‹  Previous    ·    Next  ›"=>"‹  上一页    ·    下一页  ›",
"Choose a piece"=>"选择一件家具",
"Back"=>"返回",
"Seats three. Sleeps one CEO."=>"能坐三位，或睡一位CEO。",
"The yacht is sold separately."=>"游艇需另行购买。",
"One seat. Four dependable colleagues."=>"一个座位，四位靠谱搭档。",
"A landing pad for all six remotes."=>"六个遥控器的专属停机坪。",
"Big plans. Very little hallway."=>"野心很大，玄关很小。",
"A corner for each of your four guests."=>"四位宾客，各占一角。",
"Keeps the snacks within reach."=>"让零食永远触手可及。",
"Small glow. Full-size bedside table."=>"微光点点，床头桌管够。",
"For a brighter reading of the fine print."=>"把小字条款照得一清二楚。",
"Screen and stand. Bring your own drama."=>"屏与架已备好，大戏请自带。",
"A little privacy that grows on you."=>"悄悄生长的一点小隐私。",
"All the stripes. None of the biting."=>"条纹全齐，绝不咬人。",
"A big bed for bigger dreams."=>"大床配大梦，越睡越敢想。",
"For two. Or one ambitious sleeper."=>"双人同眠，或独享整张江山。",
"A private office for your shirts."=>"衬衫们的独立办公室。",
"Because socks need a home too."=>"袜子也值得拥有一个家。",
"Give your floor some direction."=>"给地板指明一点方向。",
"Ties the room together. No tools needed."=>"轻松镇住全场，无需动用工具。",
"An out-of-office message with legs."=>"长了腿的“休假中”自动回复。",
"A very small ocean with better service."=>"迷你小海洋，服务更周到。",
"Your membership includes both arms."=>"您的会员权益包含左右双扶手。",
"A basket with a better social life."=>"社交圈比你还旺的篮子。",
"A little ventilation for long dinners."=>"漫长饭局里的透气良方。",
"Cold seat. Brief meeting."=>"冷板凳，短会议。",
"Go places without leaving the porch."=>"不出门廊，照样闯荡江湖。",
"Gives every objection a little squeak."=>"让每次反对都带点吱呀声。",
"A throne for the bottom of the board."=>"董事会末位成员的专属宝座。",
"Front row at the coffee table."=>"茶几前排VIP席位。",
"Mind the gap. There isn't one."=>"小心缝隙——根本没有缝。",
"Keys go in. Decades pass."=>"钥匙扔进去，转眼几十年。",
"Straight lines. Crooked landlords."=>"线条笔直，房东心歪。",
"Just one more page until sunrise."=>"再翻一页，天就亮了。",
"Give your feet a corner office."=>"给双脚安排一间转角办公室。",
"A rest stop between shoes."=>"换鞋途中的驿站。",
"Close enough to share a sandwich."=>"近到能分吃同一份三明治。",
"The guest list just got longer."=>"宾客名单又拉长了。",
"Home of the emergency extra plate."=>"备用加菜盘的常驻地。",
"Room for two coffees and one opinion."=>"容得下两杯咖啡，外加一个观点。",
"Built for a palace. Holds your keys."=>"皇宫级工艺，专放你钥匙。",
"One tiny coffee. A three-hour lease."=>"一小杯咖啡，续租三小时。",
"Even the legs dressed for dinner."=>"连桌腿都盛装出席晚宴。",
"Fingerprints complete the finish."=>"留下指纹，才算真正完工。",
"A whole table for one mug."=>"整张桌子，只为一只马克杯。",
"Excellent altitude for a pizza box."=>"披萨盒的最佳海拔高度。",
"The first sentence is still up to you."=>"第一句话，还得你自己落笔。",
"Every dropped pen gets an encore."=>"每支掉落的笔，都有返场演出。",
"For deals that could've been a text."=>"专谈那些发条短信就能搞定的买卖。",
"Your longest commute is to the fridge."=>"最远的通勤，就是去冰箱。",
"A promotion for your lower back."=>"给你的老腰升职加薪。",
"Take the office supply budget for a spin."=>"把办公经费拉出来转几圈。",
"Receipts go under R. Regrets too."=>"收据归R类，遗憾也归这。",
"Makes paperwork a three-point sport."=>"把文书工作变成三分球大赛。",
"Your reading list goes vertical."=>"让你的书单竖着往上长。",
"One little apartment per obsession."=>"每种执念，分一套小公寓。",
"Our CEO tried to eat the shelves."=>"我们CEO差点把货架啃了。",
"Finally, a shelf for the spare bolts."=>"备用螺丝终于有了栖身之所。",
"A home for the box of other boxes."=>"专门装各种盒子的盒子之乡。",
"Give the family albums some roots."=>"给家庭相册安个稳妥的根。",
"A board meeting for bottles."=>"瓶瓶罐罐的董事会。",
"Make a museum out of one good thing."=>"把一件好东西供成博物馆。",
"One twin per bed. Read the label."=>"单人床限睡一人，请看清标签。",
"Roll out of bed. You're nearly there."=>"滚下床，差不多就到了。",
"Take the royal side. Or both."=>"睡皇室那半边，或者全占。",
"Hospitality with a checkout date."=>"待客之道，附带退房期限。",
"Small tenant. Very demanding hours."=>"小房客一枚，作息要求极高。",
"Socks upstairs. Secrets downstairs."=>"楼上放袜子，楼下藏秘密。",
"The board has approved your face."=>"董事会已批准你的今日颜值。",
"A tree that grows jackets."=>"一棵专门长外套的树。",
"Where leftovers serve a second term."=>"剩菜在这里迎来第二个任期。",
"A short walk from bed to cold pizza."=>"从床头到冷披萨，仅几步之遥。",
"Deep storage for impulse ice cream."=>"冲动囤雪糕的深层保险库。",
"One pot away from a cooking show."=>"离个人美食节目，只差一口锅。",
"A fine stage for your favorite pan."=>"为你最爱平底锅搭的华丽舞台。",
"Dinner is three loud beeps away."=>"离晚饭还差三声“嘀”。",
"A two-car garage for bread."=>"面包片专属的双车位车库。",
"The only one here before the boss."=>"比老板还早到岗的唯一功臣。",
"Two socks enter. One gets promoted."=>"两只袜子进去，一只光荣晋升。",
"A little agitation builds character."=>"适当搅拌一下，更能磨炼性格。",
"A penthouse for potato peels."=>"土豆皮的顶层豪华公寓。",
"Empty cans deserve a second career."=>"空罐头也配拥有第二春。",
"An old rival of the family dog."=>"家里狗狗的多年宿敌。",
"High-rise housing for a breeze."=>"给清风盖的高层公寓。",
"Puts a breeze on a pedestal."=>"把一阵风请上神坛。",
"A tailwind for your ankles."=>"吹向脚踝的顺风。",
"Share your taste through the walls."=>"穿墙向邻居分享你的品味。",
"A tiny harbor for loud opinions."=>"大嗓门高见的迷你避风港。",
"One good turn deserves another side."=>"好歌就该翻面接着放。",
"Left and right finally agree."=>"左声道和右声道终于达成共识。",
"Your garage band has a headquarters."=>"你的车库乐队有总部了。",
"Your bad taste costs a quarter."=>"烂品味，投一枚硬币即可享。",
"Three initials. A lifetime of glory."=>"三个字母缩写，一辈子荣光。",
"Settle family business over the net."=>"家族恩怨，球网两边解决。",
"The chairman prefers his medium rare."=>"董事长偏爱五分熟。",
"A six-hour excuse to stay outside."=>"理直气壮在户外赖六小时的借口。",
"Front row for the neighborhood drama."=>"街坊大戏的前排观景座。",
"The ants have a standing reservation."=>"蚂蚁们早已包下常驻席位。",
"A woven landing strip for iced tea."=>"冰茶的编织降落跑道。",
"Claim your spot beside the cooler."=>"在冰桶旁抢占你的专属地盘。",
"Vice City landscaping on one leg."=>"单腿撑起的罪恶都市园林美学。",
"A private waterfall for the pigeons."=>"鸽子们的私人小瀑布。",
"Origami with an electric bill."=>"会走电表的折纸艺术。",
"A small moon on the payroll."=>"领着工资的迷你月亮。",
"For checking the bill after dark."=>"天黑后对账单专用。",
"Flowers deserve a window seat."=>"鲜花也配拥有靠窗雅座。",
"A skinny high-rise for cut stems."=>"鲜切花枝的苗条摩天楼。",
"Looks like you finished them all."=>"看样子，已经被你全消灭了。",
"Bananas get the best seat in the house."=>"香蕉坐上了全屋最尊贵的位置。",
"An apology in full color."=>"一束全彩色的诚挚道歉。",
"Your downstairs neighbor knows the solo."=>"楼下邻居都会哼这段独奏了。",
"One hand up. The other skips requests."=>"一只手高举，另一只手切点歌。",
"Bring home dinner in pixels."=>"把像素版晚餐带回家。",
"King me. It's a management decision."=>"给我升王，这是管理层决定。",
"One drum away from a very long line."=>"离排起长队，只差一只鼓。",
"The smallest arcade in the food court."=>"美食广场里最小的街机厅。",
"The back row lives three blocks away."=>"后排观众住在三条街开外。",
"The panda warranty excludes bite marks."=>"熊猫保修条款不含咬痕。",
"Two seats woven into one commitment."=>"两个座位，织进同一份承诺。",
"Drop anchor for six to eight hours."=>"抛锚歇六到八小时。",
"Let the tide take your afternoon."=>"把整个下午交给潮汐去漂流。",
"Best seat in the bay. Even inland."=>"全海湾最佳视野，内陆也适用。",
"The velvet rope starts at your knees."=>"VIP围栏从膝盖算起。",
"Seats four. Two get an armrest."=>"可坐四人，只有两位配扶手。",
"The sun sets before you get up."=>"不等你起身，太阳都下山了。",
"Our first palm to grow a light bulb."=>"我们第一棵结出灯泡的棕榈树。",
"Guide late arrivals to the sofa."=>"引导迟到的客人直奔沙发。",
"For ceilings that crave the spotlight."=>"献给渴望聚光灯的天花板。",
"Our slowest employee of the month."=>"本月最慢员工奖得主。",
"Interest builds after dark."=>"天黑之后，利息开始悄悄涨。",
"Please stop seasoning the lamp."=>"请别再给台灯撒调料了。",
"Six sides to every bright idea."=>"每个绝妙点子，都有六面闪光。",
"Deck today. Desk tomorrow."=>"今天摆甲板，明天上书桌。",
"In July it leaves a lasting impression."=>"七月一坐，印象格外深刻。",
"Your ice gets a percussion section."=>"你的冰块自带打击乐队。",
"The apple never falls far from lunch."=>"苹果落地，总离午餐不远。",
"Your drinks have come full circle."=>"你的酒水终于兜了一圈回来。",
"An excellent spot to avoid the weeding."=>"躲避除草活的绝佳掩体。",
"Watch the world do its steps."=>"看世人忙着凑步数。",
"The one canvas you're allowed to sit on."=>"唯一允许你一屁股坐上去的画布。",
"Pass the gravy downstream."=>"把肉汁顺流递过去。",
"Room for a twist and a bad idea."=>"腾出地方，来点转折和馊主意。",
"Drop your keys before they go missing."=>"趁钥匙还没失踪，先扔这儿。",
"Buy books faster than you read them."=>"买书的速度，永远快过读书。",
"Give your participation trophy a raise."=>"给你的参与奖涨点身价。",
"Every drawer can be the junk drawer."=>"每个抽屉，都能兼职杂物抽屉。",
"Keep an eye on the panda in aisle six."=>"盯紧六号通道里的那只熊猫。",
"A brief stop for the second shoelace."=>"系第二只鞋带时的短暂停靠站。",
"Your first desk job is assembly."=>"你的第一份文职工作：自己拼桌子。",
"Slide the hard work to the other side."=>"把苦差事顺手推到桌子那头。",
"Where plans meet their first eraser."=>"计划首次遇上橡皮擦的地方。",
"The trip to the printer counts as cardio."=>"去趟打印机，也算有氧运动。",
"One less excuse to cancel the meeting."=>"又少了一个取消会议的借口。",
"An extra joint for working late."=>"专为加班多加一个关节。",
"Where deadlines go to retire."=>"截止日期退休养老的地方。",
"Where rumors go to cool off."=>"谣言在这里慢慢冷却。",
"Every dinner party ends in a request."=>"每场晚宴，最后总得来首点歌。",
"The best seat for missing a note."=>"弹错音时坐得最稳的位置。",
"Entire band seeks one spare outlet."=>"全乐队苦苦寻觅一个多余插座。",
"Your acceptance speech starts here."=>"你的获奖感言，从这儿开讲。",
"Every seat is now the front row."=>"从此，每个座位都是第一排。",
"Carry a tune without learning one."=>"不用学谱子，也能一路带调走。",
"The party follows you home."=>"派对一路跟着你回家。",
"Turn the singer down diplomatically."=>"外交辞令般委婉调低主唱音量。",
"The only meeting that starts on a break."=>"唯一从“开球”开始的会议。",
"Your childhood still wants a rematch."=>"你的童年至今还想再来一局。",
"One more level. Suddenly it's breakfast."=>"再打一关，一抬头该吃早饭了。",
"The official cause of every loss."=>"每次输掉的官方指定背锅侠。",
"Take a castle before lunch."=>"午饭前先把城堡拿下来。",
"Everybody at this table is in on it."=>"这张桌上的每一个人，全都有份。",
"Turn a blank wall into a sold-out show."=>"白墙一秒变爆满演出现场。",
"The forecast comes with a volume knob."=>"天气预报还自带音量旋钮。",
"He'll still take your side of the bed."=>"他照样会抢走你那半边床。",
"For pets with a full day of nothing."=>"献给整天无所事事的毛孩子。",
"Room service at ankle height."=>"脚踝高度的客房送餐服务。",
"A private balcony for a tiny tenor."=>"小小男高音的私人小阳台。",
"The loudest way to ask for tea."=>"讨杯茶喝最震耳欲聋的方式。",
"Write your own name wrong for free."=>"免费体验把自己的名字写错。",
"The fruit gets a very short workout."=>"水果在这里做个超短健身。",
"A hot deal between two slices."=>"夹在两片面包间的热辣好买卖。",
"The roast gets its own weather system."=>"烤肉拥有了自己的独立气象系统。",
"Cut the commute from couch to cold one."=>"大幅缩短沙发到冰饮的通勤距离。",
"Every lid has a mate. Somewhere."=>"每个锅盖都有另一半，总在某处。",
"A grand reveal even for leftovers."=>"哪怕是剩饭，也要隆重揭幕。",
"Give your dryer the day off."=>"给烘干机放一天假。",
"Your socks get a ride to the cleaners."=>"你的袜子搭专车去干洗店。",
"One more shirt and it counts as a hill."=>"再多一件衬衫，就算成山头了。",
"The sock drawer is now a walk-up."=>"袜子抽屉如今升级成步行梯房。",
"Spilled the sawdust and the soda? Good."=>"木屑和汽水一块洒了？正好。",
"Take a cold front from room to room."=>"把冷空气推去各个房间。",
"The fastest way to sort loose papers."=>"整理散落文件最迅猛的方法。",
"Measure twice. Buy more wood anyway."=>"量两遍，结果照样得再买木头。",
"For jobs too heavy for the kitchen table."=>"专治餐桌扛不住的重活。",
"There's a place for that missing wrench."=>"那把失踪的扳手，本该在这里。",
"The family jewels have socket sizes."=>"传家宝都标着套筒尺寸。",
"Bring the whole garage to one bolt."=>"把整间车库的力气，拧到一颗螺栓上。",
"Tool sharpening. Arguments cost extra."=>"磨刀利器，拌嘴另收费。",
"The board has approved another hole."=>"董事会已批准再钻一个孔。",
"A lunch box for people who eat bolts."=>"啃螺丝硬汉的专属午餐盒。",
"Your song is next. It always is."=>"下一首就是你的歌，永远都是。",
"Leans in to see what you're reading."=>"凑过来看你到底在读什么。",
"He swears it's been empty for hours."=>"他发誓碗已经空了好几个小时。",
"A stunt double for your good shoes."=>"你心爱球鞋的特技替身。",
"Schedule the hunt for 3 a.m."=>"把巡猎行动定在凌晨三点。",
"A basket for your other good intentions."=>"装满你其余美好初衷的篮子。",
"Your stories get better after dark."=>"你的故事，天黑后才更精彩。",
"PandaMart calls that a grill mark."=>"PandaMart管这叫烧烤烙印。",
"Leave the barbecue sauce outside."=>"把烧烤酱留在室外吧。",
"Reserve a patch of night at noon."=>"大中午先预订一片夜色。",
"The local pigeons demand a spa."=>"本地鸽子强烈要求配个水疗池。",
"Unpaid security. Hat included."=>"无薪保安，帽子自带。",
"One wheel. Two hands. All your dirt."=>"单轮双手，兜走你全部“黑料”。",
"Give the breeze a water budget."=>"给微风批一笔水费预算。",
"Make room for the catch of the day."=>"给今日渔获腾出地方。",
"Claim your seat before the gulls do."=>"赶在海鸥之前先占好座。",
"The tropics are passing the potatoes."=>"热带风情正把土豆递过来。",
"More carving than the holiday roast."=>"雕工比节日烤肉还讲究。",
"Clean lines until dinner arrives."=>"上菜之前，线条一直都很干净。",
"A very sharp answer to where to sit."=>"关于坐哪儿的一个犀利回答。",
"See eye to eye with the bartender."=>"与酒保平起平坐，目光齐平。",
"The spare dining room folds away."=>"备用餐厅，一折就收起来。",
"Sleep like the crown owes you money."=>"睡得像皇室都欠你钱似的。",
"Just enough bed for a short stay."=>"床不大，刚好够短住几晚。",
"Your in-laws just extended their stay."=>"亲家刚通知，要再多住几天。",
"Everything you need at 2 a.m."=>"凌晨两点所需的一切，伸手就有。",
"The suitcase can take the week off."=>"行李箱这周终于可以休假了。",
"Board meeting in five. Almost human."=>"五分钟后开董事会，勉强算个人样。",
"Front row for your morning debut."=>"早间首秀，VIP前排视角。",
"A small machine with terrible timing."=>"个头不大，挑的时机烂透了。",
"Take the office to the couch."=>"把办公室直接搬上沙发。",
"Your desk doubles as a space heater."=>"这张办公桌，顺便兼职暖气片。",
"Your spreadsheets get a wider audience."=>"让你的表格收获更多观众。",
"Out of cyan. Even for black and white."=>"青色墨水耗尽，连黑白也别想打。",
"For the lost art of hanging up loudly."=>"致敬“啪”地摔话筒的失传艺术。",
"Spin the world on your lunch break."=>"趁着午休，顺手把世界转一圈。",
"Learn to sail without getting up."=>"不用起身，照样学会掌舵出海。",
"Look cultured one cover at a time."=>"靠封面装文化人，一本顶一本。",
"Two naps meet at a right angle."=>"两场午睡，在直角处完美交汇。",
"Permission to snuggle ashore."=>"获准靠岸，尽情腻歪。",
"Take a seat and become part of the show."=>"请入座，你也是这场大秀的一员。",
"Every good porch story needs a sound cue."=>"门廊里的好故事，总得配个声响。",
"Give your morning mug a waterfront lot."=>"给早茶马克杯整套海景房。",
"High ceilings. Low coffee."=>"天花板够高，咖啡桌够矮。",
"A tiny stage for one expensive candle."=>"为天价香薰蜡烛搭的迷你舞台。",
"Grandpa still runs the house on time."=>"老爷子依然把家里管得准点准时。",
"Nobody knows. The plaque costs extra."=>"没人认识是谁，铭牌还得另加钱。",
"Flowers optional. Pedestal encouraged."=>"花可以不买，底座强烈建议摆上。",
"All roads lead to the mantel."=>"条条大路，通往壁炉架。",
"Single stem seeks long-term arrangement."=>"单枝鲜花，诚征长期插瓶伴侣。",
"A porch light with a bedtime."=>"一盏到点就得睡的门廊灯。",
"Great plumage. No early morning solos."=>"羽毛华丽，好在不会大清早开嗓。",
"Flip through a gallery in your slippers."=>"穿着拖鞋，把画廊翻个遍。",
"The only mortgage paid in biscuits."=>"唯一能用饼干还月供的房产。",
"Generates enough power to impress a gnome."=>"发出的电，够让花园地精刮目相看。",
"Our lawyers say to admire it from afar."=>"法务部建议：远观即可，请勿靠近。",
"Our first seahorse with a lawn permit."=>"本社首款拿到草坪许可的海马。",
"Book a long weekend in your bathroom."=>"在自家浴室预订一个长周末。",
"For rehearsing arguments you already lost."=>"专供重演你早就吵输的那场架。",
"Executive seating. Door locks advised."=>"高管级专座，建议随手反锁。",
"Arrives rolled. Stays rolled."=>"卷着寄来，从此就卷着不动。",
"Our returns desk knows this one."=>"退货台员工对这件再熟不过。",
"Spin to find your time zone for drinks."=>"转一转，总有个时区到了喝酒点。",
"Room service has your home address."=>"客房服务直接记住了你家门牌。",
"Start a cellar on the seventh floor."=>"住七楼，照样开你的私人酒窖。",
"The neighborhood heard you got one."=>"整条街都听说你整了一台。",
"Still life. Still no offers."=>"静物画挂着，至今无人出价。",
"A better angle for your dating profile."=>"给你的交友软件头像换个好角度。",
"Keeps the score when the band forgets."=>"乐队弹忘谱了，全靠它来记分。",
"Tonight's outfit is holding auditions."=>"今晚的行头，正在试镜中。",
"Guitar included. Talent sold separately."=>"吉他附赠，天赋另购。",
"Put the band on a rolling budget."=>"让乐队经费滚着花起来。",
"A scenic ride past the same outlet."=>"风景如画，每次都路过同一个插座。",
"At last a cage for your ambition."=>"你的野心，终于有地儿关着了。",
"The only spare you want around the waist."=>"腰间唯一让人不嫌多的“备胎”。",
"Lie down and call it a practice."=>"往下一躺，就算练过了。",
"Your socks have requested privacy."=>"你的袜子正式申请了隐私权。",
"Sink in. Send for help."=>"陷进去，然后叫救援。",
"We wove our way out of a tight corner."=>"狭窄角落，硬是被我们编出路来。",
"Back by your grandmother's demand."=>"应你奶奶强烈要求，隆重回归。",
"For the friend who cuts their own bangs."=>"献给那位总自己剪刘海的朋友。",
"Seats two or one very long dog."=>"可坐两人，或一条超长腊肠狗。",
"A front row seat to family drama."=>"家庭伦理大戏前排观战席。",
"Your clutter can finally breathe."=>"你的杂物终于能喘口气了。",
"A truce between fitted sheets."=>"让床笠之间达成停火协议。",
"Shut the doors. Cleaning complete."=>"柜门一关，大扫除宣告结束。",
"Take the mess to another room."=>"把这堆乱七八糟，推去下个房间。",
"Last year's news within arm's reach."=>"去年的旧闻，伸手就够得着。",
"For cables to things you used to own."=>"专收那些早丢了主人的旧数据线。",
"For both nights of winter."=>"专为冬天那短短两晚备着。",
"Reserve with a towel before sunrise."=>"日出前，先甩条毛巾占座。",
"A cold seat when the chairs run out."=>"椅子抢光后的冰凉替补席。",
"A runway for moths."=>"飞蛾专用T台。",
"Your seedlings are moving up."=>"你的小树苗正在步步高升。",
"A water park on a lawn budget."=>"草坪预算，也能整座水上乐园。",
"A pointy hint to give you some space."=>"带刺的暗示：离我远点。",
"Named after its watering schedule."=>"名字就照着它的浇水日程起的。",
"The lobby called. It wants this back."=>"酒店大堂来电，叫你把这玩意还回去。",
"We already collected the first dividend."=>"第一笔分红，我们已经先收下了。",
"Designer holes at regular leaf prices."=>"大师级破洞，普通绿叶价。",
"An aisle for your midnight snack run."=>"专供深夜狂奔找零食的走廊。",
"Take your shoes off before the tour."=>"参观之前，请先脱鞋。",
"Wipe both feet. The bird only wipes one."=>"两只脚都蹭干净，人家鸟才蹭一只。",
"Make an entrance before you even knock."=>"还没敲门，派头先到场。",
"Late checkout is finally up to you."=>"延迟退房，这次终于你说了算。",
"Decor only. The hotel kept the key."=>"仅供装饰，真钥匙酒店留着呢。",
"Heavy enough to stay with the room."=>"沉得够呛，只配跟这屋子绑死。",
"Check your bags in for a longer stay."=>"把行李寄存在这儿，多住一阵吧。",
"One more chapter. Famous last words."=>"“再看一章就睡”——经典遗言。",
"The official home of yesterday's shirt."=>"昨天那件衬衫的官方指定住所。",
"Front row for the neighbor's barbecue."=>"隔壁烧烤派对，VIP前排观礼位。",
"Ask about our branch locations."=>"欢迎咨询我们的各家“分枝”门店。",
"That crunch was probably sand."=>"刚刚咯吱响的那口，多半是沙子。",
"Buy two. The gate looks lonely."=>"买一对吧，大门看着怪孤单的。",
"Moved inland for the school district."=>"为了学区房，一路搬到内陆来了。",
"A crystal ball for your next lawn bill."=>"预知下月草坪账单的水晶球。",
"A tiny room with a one-person lease."=>"单人租约的迷你小单间。",
"Your bookmark can see the floor."=>"你的书签能直接望见地板。",
"Bring the nightclub to book club."=>"把夜店氛围直接带进读书会。",
"For first editions and second thoughts."=>"专收初版藏书，以及事后反悔。",
"Some chapters deserve an audience."=>"有些章节，值得配上一批观众。",
"The shortest route to a spare room."=>"通往多余客房的最短捷径。",
"Finally someone else can wear that coat."=>"总算有别人能替你扛那件外套了。",
"Catch that last stray eyebrow."=>"精准捕捉最后一根跑偏的眉毛。",
"The curls have their own valet."=>"一头卷发，自有专职侍从伺候。",
"Leave your shoulders at reception."=>"把僵硬的肩膀寄存前台吧。",
"Breakfast served whenever you get up."=>"啥时候睡醒，啥时候开早饭。",
"Tell your in-laws the wait is two hours."=>"告诉亲家，排队还得等两小时。",
"Because a pint is a single serving."=>"因为一品脱，本来就是一人份。",
"The chips are stuck in row B again."=>"薯片又卡在B排掉不下来了。",
"Room service can take the night off."=>"今晚客房服务可以放假了。",
"A very expensive home for dirty plates."=>"给脏盘子安了个死贵的新家。",
"For all six bags of emergency pasta."=>"专囤那六袋应急意大利面。",
"Display your bananas while they last."=>"趁香蕉还没烂，赶紧展示出来。",
"Give the big mixer a permanent address."=>"给大号搅拌机落个永久户口。",
"Your potatoes deserve an heirloom."=>"你家的土豆，值得用上祖传家当。",
"Mud gets its own bathroom."=>"泥巴终于也有专属浴室了。",
"A lace break before the morning rush."=>"早高峰冲刺前，歇口气系个鞋带。",
"Housekeeping has a company car."=>"家政部也是有公车开的。",
"Keep the weekend packed by the door."=>"周末行囊打包好，就搁门边候着。",
"Leave the street where it belongs."=>"把街上的尘土留在它该待的地方。",
"Negotiates peace with the curtains."=>"和窗帘坐下来签份和平协议。",
"For rooms afraid of a little color."=>"专为怕颜色太跳的房间打造。",
"A soft landing for stray dust."=>"为飘散的灰尘准备的软着陆。",
"All the drama of a very good haircut."=>"剪完神级发型那样的戏剧张力。",
"Great listener. Terrible advice."=>"绝佳倾听者，给出的建议烂透了。",
"Every leaf has its own dress code."=>"每片叶子都有自己的着装规范。",
"Finally a table you can ruin on purpose."=>"终于有张能光明正大搞砸的桌子。",
"The entire rainbow on wheels."=>"把整道彩虹装上滚轮推着走。",
"A front-row seat to a blank canvas."=>"对着空白画布的VIP前排专座。",
"For the part of the night called dawn."=>"献给夜晚中名叫黎明的那一段。",
"A seat for you and your plus one."=>"为你和你的舞伴留好的座位。",
"Alphabetical until the next party."=>"按字母排好，直到下场派对搞乱。",
"Even a soloist needs some support."=>"就算独奏大师，也得有人托底。",
"Set down your drink for the encore."=>"放下酒杯，准备返场加演。",
"Your record collection has a landlord."=>"你的黑胶收藏，终于有了包租公。",
"The only square invited to jazz night."=>"爵士之夜唯一受邀的“方脑壳”。",
"Rest your feet and judge the art."=>"搁起双脚，顺便品评这幅艺术。",
"Give your weirdest purchase a promotion."=>"给你买过最怪的玩意升个职。",
"Includes a vague story about your aunt."=>"附赠一个关于你姑妈的模糊传说。",
"Your bills now have assigned seating."=>"你的账单现在都有固定座次了。",
"Just comfy enough for a short visit."=>"舒服程度，刚好够坐着短聊几句。",
"For when one mistake is never enough."=>"当犯一次错远远不够的时候。",
"The audit committee hates this one."=>"审计委员会最恨这一款。",
"Ten years of receipts and one pen."=>"十年份的收据，配一支签字笔。",
"Watch the waves without getting up."=>"不用起身，也能躺着看海浪。",
"Every weekend neatly lined up."=>"每个周末都给你码得整整齐齐。",
"Tiny luggage for a very big fish."=>"给超大鱼儿准备的迷你行李箱。",
"All tangled up since the last trip."=>"打从上趟出海，就一直缠成一团。",
"Keep the wet stuff out of the car."=>"湿漉漉的家伙，别往车里塞。",
"Bring half the beach home with you."=>"顺手把半片海滩带回家。",
"A pit stop for your coffee."=>"咖啡的维修站进站区。",
"Find the bolt you dropped last year."=>"找回你去年掉在车库的那颗螺栓。",
"A low profile in a high-rent district."=>"高租金地段里的低调做派。",
"An impressive collection of air."=>"令人叹为观止的空气收藏。",
"Some assembly still on the shelf."=>"还有几个零件，仍在架子上待装。",
"Just a trim. Famous last words."=>"“就稍微修一点点”——经典遗言。",
"Space travel for the freshly permed."=>"刚烫完头的太空漫游舱。",
"Your bobby pins are moving out."=>"你的黑色发卡正准备搬出去单过。",
"An open invitation to overdress."=>"盛装出席的公开邀请函。",
"She said five more minutes in 1998."=>"她1998年就说“再等五分钟”。",
"Think twice about the matching ones."=>"买情侣款之前，可千万三思。",
"Building permits sold separately."=>"施工许可证另行购买。",
"Somebody saved you a seat at snack time."=>"加餐时间，有人替你留好了座。",
"One quarter closer to the dentist."=>"每投一枚硬币，离牙医又近一步。",
"A helipad under every couch."=>"每张沙发底下都有座停机坪。",
"For meetings held at carpet level."=>"专为贴地毯高度召开的会议打造。",
"The water alone is fourteen dollars."=>"光这瓶水就得十四美金。",
"Five stars for carrying your baggage."=>"扛行李这一块，给五星好评。",
"A warm welcome at all hours."=>"全天候二十四小时热烈欢迎。",
"The first stop for room keys."=>"房卡进门的第一站。",
"Late checkout starts right here."=>"延迟退房的美梦，从这儿开始。",
"The sea legs go under the table."=>"跑船练出的双腿，请往桌底下放。",
"A full day of doing very little."=>"什么正事都不干的充实一天。",
"At last you have a fan."=>"你终于也是有“粉”的人了。",
"Find your sandals after sunset."=>"日落之后，照样找得着你的凉拖。",
"Knows who took the last pineapple."=>"谁拿走了最后一个菠萝，它门儿清。",
"Finally a good place to make a mess."=>"总算有个顺手搞得一团糟的好地方。",
"Room service for the thirsty ones."=>"专治口渴患者的客房送饮服务。",
"Follows the sun for a living."=>"靠追着太阳跑讨生活。",
"A hedge with a salon membership."=>"办了美发沙龙会员卡的树篱。",
"The only bug we ship on purpose."=>"本店唯一故意发货的“Bug”。",
"Give that green spaghetti a home."=>"给那坨绿意面找个新家。",
"Four walls deserve a fifth wheel."=>"四面墙里，偏要多添这“第五轮”。",
"Mostly stuffing. Entirely in charge."=>"一肚子填充物，却掌管全场。",
"Two shelves for last night's dishes."=>"两层搁板，专放昨晚的脏碗。",
"Tiny parking spots for syrup."=>"为糖浆瓶划出的迷你停车位。",
"Your downstairs alarm clock."=>"专响在楼下的闹钟。",
"Small pot. Big plans for the morning."=>"壶虽小，早上的野心可不小。",
"Make the oranges talk."=>"把橙子榨出汁，让它们开口说话。",
"Safe house for a wanted loaf."=>"通缉犯法棍面包的安全屋。",
"Seats three or one with a blanket."=>"可坐三人，或裹毯子躺一人。",
"Keep the popcorn within arm's reach."=>"把爆米花留在伸手就抓得到的地方。",
"Please rewind. We know where you live."=>"请倒带再还，我们知道你住哪儿。",
"Let the whole block hear the trailer."=>"让整条街都听见预告片声浪。",
"A soft landing for the remote."=>"给遥控器准备的温柔降落垫。",
"Tropical lighting for a rainy sequel."=>"给下雨天的续集打上热带高光。",
"Every great disguise starts here."=>"每一场神级伪装，都从这里起步。",
"For sitting through a long stitch."=>"专供坐穿漫长针线活的耐坐之选。",
"Even the fine print looks guilty."=>"连小字免责条款看着都像做了亏心事。",
"A little jail for runaway yarn."=>"专门关押越狱毛线球的小监狱。",
"Your new excuse to stay in."=>"你宅家不出门的新借口。",
"The head of our foam department."=>"我司海绵部门的一把手。",
"The next round is on the table."=>"下一轮，这就摆上台面。",
"Where the boss sits with the books."=>"老大坐镇看账本的专座。",
"Line up the usual suspects."=>"让老熟人们排好队报到。",
"Make big decisions in your slippers."=>"穿着拖鞋，就把大事给拍板了。",
"Seats everyone who could have emailed."=>"坐得下所有本来发个邮件就行的人。",
"One slot for every final notice."=>"每张最后通牒，都有专属插槽。",
"Draw an arrow up. Meeting over."=>"画个向上箭头，散会。",
"Tell the kitchen to hold your calls."=>"让厨房先替你挡掉所有来电。",
"Our CEO's favorite musical instrument."=>"本公司CEO最钟爱的乐器。",
"Local news starts in your spare room."=>"本地新闻，从你家客房开播。",
"Settle in for a very long story."=>"坐稳了，这故事可长着呢。",
"Give your inside voice a big break."=>"让你轻声细语的那面彻底放个假。",
"A screen with a generous backside."=>"一台后背份量十足的屏幕。",
"Your gear flies first class."=>"你的装备也能坐头等舱起飞。",
"Five seats for next year's starters."=>"为明年首发阵容留好的五个座位。",
"A court order to tidy up."=>"法院强制执行的整理令。",
"Reserved parking for two wheels."=>"两轮座驾专属预留车位。",
"Put your glory days on the shelf."=>"把你的辉煌岁月摆上展架。",
"First place in online shopping."=>"网购大赛第一名得主。",
"The real reason we joined the gym."=>"我们办健身卡的真正原因。",
"Give those deck shoes shore leave."=>"给你的帆船鞋放个上岸假。",
"Old sailors called this a night light."=>"老水手管这玩意儿叫小夜灯。",
"All the joy of skipping marina fees."=>"省下码头停泊费的纯粹快乐。",
"Your beach vacation in a bowl."=>"一碗装下你的海滩假期。",
"Housebroken since the sawmill."=>"打从锯木厂出来就学会乖了。",
"Every shelf is a project for later."=>"每层搁板，都是留给以后的工程。",
"Stow the good china before high tide."=>"涨潮前先把好瓷器收稳。",
"Check out whenever you wake up."=>"什么时候睡醒，什么时候退房。",
"A second bedroom for your coats."=>"专供大衣过夜的第二卧室。",
"Front row seat for your alarm clock."=>"给闹钟准备的前排VIP座。",
"Seats one person or six outfits."=>"能坐一个人，或堆六套衣服。",
"Get crumbs in bed like royalty."=>"像皇室一样在床上掉饼干渣。",
"Give your fancy soap the top shelf."=>"把你那块贵香皂供上顶层。",
"A dry runway for ten little toes."=>"十根脚趾专属的干燥跑道。",
"Three towels too nice to use."=>"三条精致到舍不得用的毛巾。",
"The board approves a long bath."=>"董事会一致批准你泡个长澡。",
"Leave a little room for gossip."=>"给八卦消息留出一点空间。",
"A cozy corner for spilling the tea."=>"适合爆料吃瓜的温馨一角。",
"Bring the whole menu to the sofa."=>"把整份菜单端上沙发。",
"One more cup before we get to work."=>"干活之前，再续最后一杯。",
"Give dessert the podium it deserves."=>"给甜点应得的领奖台。",
"Bring window shopping indoors."=>"把逛橱窗的快乐搬进家里。",
"Let the small stones have their day."=>"让小石子也有出头之日。",
"A model who works for necklaces."=>"只为项链打工的敬业模特。",
"Even a watch needs time off."=>"就算手表，也得有喘口气的工夫。",
"One drawer for every missing earring."=>"专收失踪耳环的专属抽屉。",
"Five more minutes start here."=>"“再睡五分钟”就从这儿开始。",
"Pours lemonade. Moonlights as a vase."=>"正职倒柠檬水，兼职当花瓶。",
"Two seats for the low notes."=>"为低音预留的两个座位。",
"Your drink made the guest list."=>"你的酒水成功跻身嘉宾名单。",
"Give every mixtape its own address."=>"给每盘混音带都分配个门牌号。",
"Slow jazz deserves soft lighting."=>"慢爵士就该配点温柔灯光。",
"Bare feet get backstage passes."=>"光脚丫专享的后台通行证。",
"A little romance for the windowsill."=>"给窗台添上一抹小浪漫。",
"Demands its own dressing room."=>"排场大到非得有间独立更衣室。",
"Eight legs would be an understatement."=>"说它八条腿都算保守了。",
"Survives even our accounting office."=>"连我们财务部都能扛得住的结实货。",
"A crown for the sunny corner."=>"给阳光角落戴上的王冠。",
"Year-round foliage with benefits."=>"全年常绿，还附带额外福利。",
"Make the next table yourself."=>"下一张桌子，轮到你自己动手了。",
"A very steady pony for the shop."=>"工坊里最稳当的小木马。",
"The start of a beautiful bookshelf."=>"一个漂亮书架的伟大起点。",
"Every corner has two sides."=>"每个拐角，都有两副面孔。",
"Holds a grudge and a two by four."=>"既能记仇，也能咬住一根木方。",
"The outlet is always one wall over."=>"插座永远长在隔了一堵墙的那头。",
"The future has a reservation for two."=>"未来已为你预留双人席位。",
"A seat while fate checks its calendar."=>"命运翻日程表时，先坐这儿等会儿。",
"Set the mood for a vague prediction."=>"为模棱两可的预言拉满氛围。",
"I see another purchase in your future."=>"我预见你不久后又得剁手了。",
"A little peace with a long echo."=>"片刻宁静，配一段悠长回响。",
"Still dressed for the grand opening."=>"还穿着盛大开业那天的行头。",
"First sofa. Last moving favor."=>"人生第一张沙发，也是最后一次帮人搬家。",
"Seats four for instant noodles."=>"足够四个人围坐着吸溜泡面。",
"The first closet you can carry solo."=>"第一个你一个人就能拎走的衣柜。",
"A bright idea on a short budget."=>"预算不多时灵光一现的好点子。",
"Your landlord sends their thanks."=>"你的房东向你发来感谢信。",
"Heavy enough to stay out of the mail."=>"重到邮递员看了连夜拒收。",
"Put a little order in your rotation."=>"给你轮着宠幸的家当排排队。",
"Park the sparks somewhere tidy."=>"给乱蹦的火星找个规矩车位。",
"Everyone needs a little support."=>"人这一辈子，总得找点依靠。",
"Even dirt bikes take a seat."=>"连越野摩托都得有个地方落座。",
"Keep a souvenir from that last jump."=>"上次飞车跳台留下的纪念品。",
"Give your onions room to breathe."=>"给你的洋葱留点喘气的空间。",
"Every dinner party ends here."=>"每场晚宴的终点站。",
"Breakfast for six in one flip."=>"翻一次面，搞定六人份早餐。",
"The fries have their own apartment."=>"薯条这下住上单身公寓了。",
"Enough tea for the entire night shift."=>"够整个夜班喝的茶水供应。",
"Let gravity finish the dishes."=>"剩下的洗碗活儿，交给地心引力。",
"For the ball that got away."=>"献给那颗飞出界外的球。",
"A little push toward greatness."=>"推你迈向伟大的小小助力。",
"Nine friends sold separately."=>"其余九位朋友需另行购买。",
"The best seat for armchair racing."=>"客厅飙车手的头等宝座。",
"Keep your best ideas in the top drawer."=>"把最好的点子都藏进最上层抽屉。",
"Your collection has room to grow."=>"你的藏品还有的是地方继续膨胀。",
"Thousands of miles between two covers."=>"两页封面之间，藏着万里路。",
"Finally a car that fits in the house."=>"终于有辆车能直接开进屋里了。",
"Fold today. Hibernate tomorrow."=>"今天叠起来，明天去冬眠。",
"Dinner just acquired a dress code."=>"吃顿晚饭突然也有了着装要求。",
"Fancy enough to charge a cover."=>"气派到门口都能收门票了。",
"Takes a night off from the outlet."=>"今晚放插座一马，不用插电了。",
"Get ready for your close-up."=>"准备好迎接你的大特写镜头吧。",
"Give the spare supplies a promotion."=>"给备用耗材升个职。",
"Meet the back of the top shelf."=>"来认识一下顶层架子的最深处。",
"For boxes that prefer a chauffeur."=>"专供那些想坐专车的纸箱。",
"For a driveway with a colorful past."=>"专治那条污渍斑斓的车道。",
"Every spill deserves a getaway car."=>"每次泼洒都配得上一辆接应逃跑的车。",
"An entire errand in one trip."=>"跑一趟就把所有杂事全办齐。",
"A forest with a very short commute."=>"通勤时间极短的一片小森林。",
"Thrives on your busy schedule."=>"越是忙得顾不上它，它越是野蛮生长。",
"A big green welcome for the windowsill."=>"窗台上最绿意盎然的迎宾员。",
"Your kitchen gets its first garden."=>"你的厨房终于拥有了第一座小花园。",
"A dozen ways to say sorry."=>"一打用来道歉的体面理由。",
"Crop the mess out of your next call."=>"下次视频通话，把乱摊子全裁出镜头。",
"For the long night after a short shoot."=>"片场拍一会儿，回来熬一整夜。",
"A home for every missing lens cap."=>"给每个失踪的镜头盖一个家。",
"Find out next week if you blinked."=>"刚才到底眨眼没，下周洗出来才知道。",
"Sunshine on the other cheek."=>"连另一边脸颊也晒到太阳。",
"A whole dressing room with a handle."=>"装上提手就能拎走的整间更衣室。",
"Room for six and a rules dispute."=>"坐得下六个人，外加一场规则嘴仗。",
"Pick a seat before someone calls it."=>"趁别人还没抢占，赶紧挑个座。",
"It pays to know the banker."=>"跟管钱的混熟了就是有好处。",
"Left foot red. Right knee regrets."=>"左脚踩红圈，右膝当场后悔。",
"Bribes for whoever keeps score."=>"送给记分员的一点小心意。",
"See who hides a card up their sleeve."=>"看看到底是谁把底牌藏在袖子里。",
"Your music collection gets top billing."=>"你的音乐收藏终于登上头牌。",
"One track turns into both sides."=>"只想听一首歌，结果AB面全听完。",
"Three knobs. One noise complaint."=>"三个旋钮，换来一张扰民投诉。",
"Introduce the neighbors to your taste."=>"让左邻右舍见识一下你的品味。",
"Rewind to the good part."=>"倒带回最精彩的那一段。",
"Build your empire one muffin at a time."=>"一次一个马芬，打下你的商业帝国。",
"Keep the change. Count it first."=>"零钱不用找了——但我得先数一遍。",
"Window shopping for the hungry."=>"专为饿肚子准备的逛橱窗。",
"A soft landing for a hard crust."=>"给硬面包皮安排一次软着陆。",
"Now the last slice has a roof."=>"最后那片面包总算有个遮风挡雨的屋顶了。",
"Serve the early shift twice."=>"早班的客人还能连着加两轮。",
"Now you can sort by spine color."=>"这下终于能按书脊颜色强迫症归类了。",
"One more page. There goes Sunday."=>"再翻一页，整个周日就没了。",
"Hold my tea. The plot just thickened."=>"帮我端着茶，剧情突然高能起来了。",
"Read past bedtime on company time."=>"上班时间熬夜看书，全算公司报销。",
"Tour mansions without the shoe covers."=>"不用套鞋套就能逛遍豪宅。",
"Your contacts survived the outage."=>"断网断电，你的人脉通讯录倒还健在。",
"Room for six self-appointed experts."=>"能坐六位自封的民间专家。",
"Take a seat before the second flight."=>"第二轮品酒上来前，先找座坐下。",
"The good labels get the front row."=>"好酒标都得摆在第一排撑门面。",
"Finally a use for the fruit bowl."=>"果盘总算派上正经用场了。",
"Make takeout look like an anniversary."=>"把外卖吃出纪念日大餐的仪式感。",
"The best seat for a glass house."=>"玻璃房里的头等雅座。",
"An entire climate on your sideboard."=>"餐边柜上自带一套独立小气候。",
"Several stories. No stairs required."=>"好几层楼的景致，一步楼梯都不用爬。",
"An open floor plan with a low ceiling."=>"开放式户型，就是层高矮了点。",
"A studio flat for the family pet."=>"给家里宠物置办的开间小公寓。",
"Your flight boards in another hour."=>"离你的航班登机还有整整一小时。",
"A layover for your airport coffee."=>"机场咖啡的中转停靠站。",
"All the news from three months ago."=>"三个月前的新闻，这里一应俱全。",
"One trip from the car. Make it count."=>"下车只拎这一趟，千万别掉链子。",
"Leave room for the hotel slippers."=>"记得给顺回来的酒店拖鞋留地方。",
"Plan the trip from the good couch."=>"瘫在舒服沙发上规划你的远行。",
"Your neighbors asked us to stock these."=>"这批货是你邻居指名道姓催我们进的。",
"Store your savings on their side."=>"把你的私房钱存到他们那一边。",
"Enter your initials. We own them now."=>"输完你的名字缩写，这战绩就算归我们了。",
"Save your seat with a single quarter."=>"一枚两毛五硬币就能替你霸住机台。",
"Cold drinks. Even colder refund policy."=>"冷饮冰爽，退款政策更透心凉。",
"The blue ones cost an extra ticket."=>"蓝色的那款得多加一张兑换券。",
"Point at the top shelf and dream."=>"指着最顶层的大奖做做美梦吧。",
"Yours for just four thousand tickets."=>"只要四千张积分券，立刻抱回家。",
"Your insurer approved half a nap."=>"你的医保公司只批了半场午睡。",
"Take the paperwork on rounds."=>"查房的时候顺便把文书也带上。",
"Your appointment was two hours ago."=>"你的预约号其实两小时前就过号了。",
"Watch your heart rate at checkout."=>"结账看账单时，盯紧自己的心率。",
"Every bandage has a billing code."=>"每一卷绷带都对应着一串收费代码。",
"Take your shoes and wallet off first."=>"脱鞋之前，先把钱包也一并交出来。",
"The day shift left you a sticky note."=>"白班同事给你留了张便利贴。",
"Your back just joined the union."=>"你的老腰刚刚正式宣布加入工会。",
"File complaints in the bottom drawer."=>"所有投诉建议，请归档至最底层抽屉。",
"Send a PDF the long way around."=>"用最折腾的方式发一份PDF。",
"Leave a coat so you look busy."=>"椅背搭件外套，假装自己忙得不可开交。",
"We pay you. You pay us back in coins."=>"我们给你发工资，你再投币还给我们。",
"The cat has reserved both cushions."=>"两个软垫已经被猫主子全包了。",
"Listen to the neighbors in comfort."=>"舒舒服服地偷听隔壁动静。",
"Warm pastries in the afternoon sun."=>"午后阳光里刚出炉的热点心。",
"For when the sun clocks out."=>"专等太阳打卡下班后上岗。",
"Our only bird with a snooze button."=>"全场唯一带贪睡按钮的鸟。",
"A seaside breeze on a city budget."=>"花城里人的预算，吹海边一样的风。",
"Put a glass of water within elbow range."=>"把水杯放到一抬手肘就够得着的地方。",
"Read the fine print before bed."=>"睡前先看清那行小字条款。",
"Nine more minutes on the company dime."=>"多赖床九分钟，全算在公司账上。",
"For the chair you keep clothes on."=>"专为你那张堆满衣服的椅子而生。",
"Give the floor pile a proper address."=>"给地上那堆杂物一个正式住址。",
"Step one was closing the shopping app."=>"第一步，得先关掉购物软件。",
"Room for one laptop and half a lunch."=>"刚好放下一台笔记本和半顿午饭。",
"A front row seat to your own deadline."=>"死线逼近现场的前排观景位。",
"Prove to the neighbors you study."=>"亮给邻居看，证明你真在用功。",
"Bills go here until payday."=>"发薪日之前，账单都先压在这儿。",
"One essay. Forty open tabs."=>"一篇论文，开了四十个浏览器标签页。",
"For every draft before the good one."=>"献给最终定稿前的所有废稿。",
"One beep wakes the entire studio."=>"哔一声，整间开间公寓全醒了。",
"The only roommate up before you."=>"唯一一个比你起得还早的室友。",
"A little cardio before breakfast."=>"早饭前先来点有氧运动。",
"Six more reasons to skip the dishes."=>"又多了六个不洗碗的好理由。",
"Be ready when the blender lid pops."=>"搅拌机盖子崩飞时可得接稳了。",
"Fits two plates and one rent hike."=>"摆得下两只餐盘，也扛得住一轮涨租。",
"Buy a second one if the date goes well."=>"约会要是顺利，回头再买第二把。",
"Carry dinner the full six feet."=>"护送晚饭走完漫漫六英尺长路。",
"One for you. One for more pasta."=>"一个给你，另一个用来多装点意面。",
"Keep the peace with two hot sauces."=>"备齐两瓶辣酱，维持家庭和平。",
"Dim enough to hide the takeout boxes."=>"暗到刚好能把外卖盒藏进阴影里。",
"Hide the cables before company arrives."=>"客人进门前，先把乱线塞好。",
"Watch the ads that paid for this app."=>"收看养活这款应用的金主广告。",
"Your neighbors get the soundtrack free."=>"左邻右舍免费获赠全程背景原声。",
"Finally own a movie until it scratches."=>"终于彻底拥有一部电影——直到碟片刮花为止。",
"The director insisted on six endings."=>"导演死磕到底，硬拍了六个结局。",
"No one can kick the back of your seat."=>"总算没人能踹你椅背了。",
"Keep knife marks off the rental."=>"别把租来的房子切出刀痕。",
"Fewer surprises in the kitchen drawer."=>"少点打开厨房抽屉时的惊吓。",
"For the recipe you almost followed."=>"献给那份你差点就照着做的菜谱。",
"A second chance for leftover rice."=>"给昨天的剩米饭一次重生的机会。",
"Avoid the dishes for three more days."=>"再理直气壮地拖三天不洗碗。",
"Every spoon gets a window seat."=>"每把勺子都能坐上靠窗雅座。",
"One drawer for socks awaiting a match."=>"专收落单袜子的相亲等候抽屉。",
"A waiting room for your good jeans."=>"你的宝贝牛仔裤专属候诊室。",
"Keep your spare keys in the same place."=>"把备用钥匙老老实实归到同一处。",
"Also a fine home for old receipts."=>"顺便给陈年小票找个安身之所。",
"Holds a week of almost clean clothes."=>"能装下一整周“勉强还能穿”的衣服。",
"Take a seat for your standing ovation."=>"坐下来，好好享受属于你的全场起立鼓掌。",
"Three chords and a place to start."=>"三个和弦，加一个起步的地方。",
"Catch every note and passing siren."=>"连每个音符和路过的警笛声都一并收音。",
"Scales today. Sold-out shows tomorrow."=>"今天练音阶，明天门票售罄。",
"Give that interview suit a vacation."=>"给那套面试西装放个长假。",
"Start a band before naming it."=>"先把乐队组起来，名字以后再想。",
"A peace offering to the next unit."=>"献给隔壁住户的一份和平赔礼。",
"Boo the ref from the comfort of home."=>"舒舒服服窝在家里嘘裁判。",
"Make room for all those close calls."=>"给那些擦肩而过的险胜腾出位置。",
"Practice your swing outside please."=>"挥杆练习麻烦移步室外。",
"The ball is still under contract."=>"这颗球目前还在合约期内。",
"Ask us who signed it after checkout."=>"谁签的名？结账后再悄悄问我们。",
"Skip the season and buy the trophy."=>"省下整个赛季，直接把奖杯买回家。",
"A seat for the last sock to come off."=>"脱最后一只袜子时的专属座位。",
"Hotel treatment with your own laundry."=>"用自家待洗的衣服，享受酒店级待遇。",
"For the day your rent goes up."=>"专供房租涨价那天使用。",
"Clean hands look good on the books."=>"手洗干净，做账才好看。",
"Your guests packed chargers instead."=>"你的客人包里只塞了充电器，没带这个。",
"The reserve fund everyone understands."=>"人人都看得懂的应急储备金。",
"We recommend taking business calls in another room."=>"建议去别的房间接生意电话。",
"The deed remains in your name as a courtesy."=>"房产证还写你名字，算是给足了面子。",
"A warm welcome, regardless of the hour."=>"不管几点回家，都有热烈迎接。",
"An excellent listener with very little to declare."=>"极佳的倾听者，也没什么要申报的。",
"Our largest cat. The scratching post is now a structural expense."=>"本店最大号猫咪，猫抓板现已列入房屋结构开支。",
"Black tie for the living room. Black fur for the white sofa."=>"客厅里的黑礼服，白沙发上的黑猫毛。",
"A local celebrity who appreciates a private address."=>"偏爱私密豪宅的本地名流。",
"For clients who read the cat policy very carefully."=>"专供把养猫条款逐字研读过的客户。",
"Excellent company until the pantry inventory comes due."=>"极佳的陪伴，直到盘点储藏室库存那一刻。",
"A compelling reason to upgrade the air conditioning."=>"升级全屋空调的绝佳理由。",
"Our most independent client in the canine division."=>"犬类部门里最有主见的住客。",
"The only gold in our catalog that sheds."=>"商品目录里唯一会掉毛的“真金”。",
"Two opinions on dinner. A single line on the invoice."=>"晚餐有两种意见，账单只占一行。",
"The neighborhood association has requested a meeting."=>"业主委员会已发来约谈邀请。",
"A smile worthy of a waterfront listing."=>"配得上海景豪宅的标志性微笑。",
"For collectors who prefer their crocodilians compact."=>"献给偏爱迷你鳄鱼的收藏家。",
"Length quoted in feet. Delivery quoted in coils."=>"长度按英尺报价，配送按盘成几圈计算。",
"The easiest way to add a splash of orange to the room."=>"为房间添一抹亮橙的最省心方式。",
"Royalty with remarkably little luggage."=>"行李极少的贵族贵宾。",
"An old soul with a firm position on personal space."=>"老派灵魂，对个人空间有坚定立场。",
"Our sunniest client in a limited color."=>"限定配色的阳光小可爱。",
"The jewelry department is still looking for this one."=>"珠宝部门至今还在找它。",
"Always the first to know the mail has arrived."=>"永远第一个知道快递到了。",
"A generous lap dog by its own assessment."=>"按它自己的评估，它完全是只小型膝上犬。",
"Impeccable posture, even on a day off."=>"哪怕休息日，体态也无可挑剔。",
"A broad smile and a serious appetite for attention."=>"灿烂的笑容，以及极度渴望关注的心。",
"Small enough for a studio. Snores like a tenant upstairs."=>"体型小到住得下开间，鼾声大得像楼上租客。",
"Formal expression. Entirely informal manners."=>"表情一本正经，举止全无章法。",
"A management position in a very small package."=>"迷你身材里住着一位大老板。",
"Twice the usual dog per inch of height."=>"每英寸身高含狗量翻倍。",
"Already has a better plan for the furniture."=>"对你的家具布置早有了更妙的打算。",
"Keeps an accurate head count at family dinners."=>"家庭聚餐时精准清点在场人数。",
"An early riser with strong opinions about your schedule."=>"早起达人，对你的作息颇有意见。",
"A regular appointment at the salon is customary."=>"定期预约美容沙龙是基本礼仪。",
"A full social calendar in a carry-on size."=>"登机箱大小的身躯，排得满满的社交日程。",
"Your black trousers will remember every visit."=>"你的黑裤子会记住它的每一次光临。",
"Our furniture inspector works entirely on its own schedule."=>"本店家具质检员完全按自己的时间表上班。",
"A splash of red and a running commentary."=>"一抹亮红，附带全程实时解说。",
"Our staff tries to match that enthusiasm every morning."=>"我们的员工每天早上都在努力追上它的热情。",
"Choose your words carefully around the new tenant."=>"在这位新住客面前说话可得小心措辞。",
"A modest investment in lively conversation."=>"一笔换来热闹聊天的划算投资。",
"Kindly check your pockets before filing a missing item report."=>"报失之前请先翻翻自己口袋。",
"A distinguished guest with no interest in table manners."=>"身份尊贵，但对餐桌礼仪毫无兴趣。",
"Your snack budget is now a shared account."=>"你的零食预算现已变成共同账户。",
"At last, someone in the house who dresses for dinner."=>"家里终于有位会穿正装吃晚饭的成员了。",
"A local classic, now available without the plastic lawn stake."=>"本地经典名片，这次不带塑料草坪支架。",
"A discreet companion for clients who keep late hours."=>"夜猫子客户最安静贴心的伴侣。",
"A stately profile for your next family portrait."=>"为下一张全家福增添庄重侧影。",
"Consider the good towels spoken for."=>"家里最好的毛巾就算被它预定了。",
"A hands-on consultant for your waste management needs."=>"亲自下场的垃圾管理顾问。",
"A fine coat and an excellent poker face."=>"华丽的皮毛，外加一张完美的扑克脸。",
"Comes with its own luggage."=>"自带随身行李。",
"A soft spot in a hard property market."=>"冷酷楼市里的一处温柔寄托。",
"Parked vehicles"=>"已停放车辆",
"Model, plate or bay"=>"车型、车牌或车位",
"No matches. Press B on Search to erase a character."=>"无匹配结果。在搜索栏按 ○ 可删除字符。",
"Manage empty PandaMart vehicles parked in your garages."=>"管理停放在你车库中的空置 PandaMart 载具。",
"Hire a private security detail for the railings, sun deck and lift halls. They sail with you."=>"为甲板护栏、阳光甲板和电梯厅雇佣私人安保小队，随船同行。",
"Book a troupe of club dancers to perform around the stage, promenade and sun deck."=>"预约一支夜店舞团在舞台、长廊与阳光甲板巡演。",
"Stash or collect cash at several spots aboard. They share your home stash. The piles grow with the balance."=>"在船上多处存取现金，与住宅储物点互通，现金堆会随余额增长。",
"Landing unavailable. You are still on this deck."=>"无法登船/着陆，你仍位于当前甲板。",
"Shallow water ahead. The captain has stopped. Choose another waypoint."=>"前方水浅，船长已停船。请重新选择导航点。",
"The captain has stopped. The helm is unavailable."=>"船长已停船，目前无法掌舵。",
"You left your cruise ship. She waits where you left her."=>"你已离开邮轮，它会在原地等候。",
"You are on the top deck of your cruise ship. Hold Y here to take the helm."=>"你正位于邮轮顶层甲板，在此长按 △ 即可掌舵。",
"You are on the Dalton Island jetties. Your cruise ship waits where you left her."=>"你正位于道尔顿岛码头，邮轮会在原地等候。",
"You are on the top deck of your cruise ship."=>"你正位于邮轮顶层甲板。",
"The lift did not come. Try again."=>"电梯没有响应，请重试。",
"Press Y to stop and go back on deck."=>"按 △ 停止并返回甲板。",
"The captain cannot go on this way. The ship has stopped."=>"前方无法通航，邮轮已停下。",
"A motor yacht, 28 m long, with decks you can walk on. Open My Vehicles on the phone and choose Request: pick it up at its marker in the water. Once it is yours, a crew and deck furniture can be bought from this page."=>"全长 28 米、甲板可自由行走的机动游艇。在手机“我的载具”中选择呼叫，前往水上标记处登船。拥有后可在本页雇佣船员并购置甲板家具。",
"A motor yacht, 26 m long, with a flybridge and decks you can walk on. Open My Vehicles on the phone and choose Request: pick it up at its marker in the water. Once it is yours, a crew and deck furniture can be bought from this page."=>"全长 26 米、带飞桥且甲板可自由行走的机动游艇。在手机“我的载具”中选择呼叫，前往水上标记处登船。拥有后可在本页雇佣船员并购置甲板家具。",
"stairs deck"=>"楼梯甲板",
"theatre deck"=>"剧院甲板",
"deck 14 track"=>"14 层甲板跑道",
"pool deck"=>"泳池甲板",
"helipad"=>"停机坪",
"Move closer to the dealer's window."=>"请靠近武器商人的交易窗口。",
"Checking order..."=>"正在核对订单……",
"No clear water nearby. Request your boat near a marina."=>"附近没有开阔水域，请在码头附近呼叫船只。",
"Acquire"=>"收购",
"A penthouse with a view of everything and a lift that sees nothing."=>"尽览全城风光的顶层豪宅，外加一部什么都看不见的电梯。",
"The rate is weekly. The guest book is blank."=>"按周计费，宾客登记簿永远空白。",
"A sea view, thin walls and neighbours who have learned not to listen."=>"海景相伴、墙体偏薄，好在邻居们早已学会装作没听见。",
"Waterfront adjacent. The neighbours do not ask questions. Neither do we."=>"紧邻水岸。邻居从不多问，我们也一样。",
"The pool is private. The flamingo stays."=>"泳池私密，火烈鸟归这里留下。",
"The neighbours already have a story for you."=>"邻居们早就帮你编好了一套说辞。",
"No check-out time. No forwarding address."=>"没有退房时间，也没有转寄地址。",
"Pool out back. Ocean just beyond it."=>"后院是泳池，泳池之外便是大海。",
"Upstairs in Little Cuba. The previous tenant left the computer."=>"小古巴楼上，前任租客把电脑留了下来。",
"The bar stays. The regulars have other plans."=>"吧台照常营业，常客们另有打算。",
"A quiet street. It stays quiet."=>"一条安静的街道，并且会一直安静下去。",
"Modest, private, and a long way from anyone who might ask."=>"低调、私密，远离任何爱打听的人。",
"A doorman, a concierge, and a shared understanding that you were never here."=>"配有门卫和礼宾员，大家默契地一致认为你从未在此出现过。",
"The motel's best room. The management remembers nothing."=>"这家汽车旅馆最好的房间，管理层什么都不记得。",
"Sand at the door and nobody within shouting distance."=>"出门就是沙滩，呼喊范围内空无一人。",
"A steady trade and very tidy books."=>"生意稳定，账本干干净净。",
"Cars come out clean. So does everything else."=>"车子洗得一干二净，其他一切也是。",
"By the water. The regulars have short memories."=>"临水而建，常客们记性都不太好。",
"Out in the Keys, where nobody gives their real name."=>"地处群岛，这里没人报真名。",
"Loyal customers and no paperwork worth reading."=>"回头客众多，且没有任何值得翻看的文书记录。",
"The cash is counted in the back room, twice."=>"现金在后屋清点，而且点两遍。",
"Entertainment for adults. Discretion for the owner."=>"成人娱乐场所，替老板严守秘密。",
"A trailer with excellent ventilation and no visitors."=>"通风极佳的拖车，从无访客打扰。",
"Agriculture, broadly speaking."=>"广义上讲，算是农业。",
"Storage and distribution. The inventory is not itemised."=>"仓储与分销，库存从不列明细。",
"Chemistry, practised a long way from town."=>"远离市区的化学实验。",
"Imports arrive by sea. Customs are not involved."=>"货从海路进口，海关不参与。",
"The night shift keeps its own books."=>"夜班有自己的一套账本。",
"On paper, the mill deals exclusively in timber."=>"明面上，这家锯木厂只做木材生意。",
"Your interests at a glance. Keep this page to yourself."=>"你的产业一览，此页请勿外传。",
"Beta No Refunds."=>"测试版，概不退款。",
"The captain will take her there. Arrival is not announced."=>"船长会将其驶往目的地，抵达不作通告。",
"An addition to the ship, billed quietly."=>"邮轮增配项目，账单悄悄结算。",
"Larger, quieter, and moored wherever you prefer."=>"更大、更安静，你想停泊在哪就停在哪。",
"For the client who finds dry land a little crowded."=>"献给觉得陆地有点拥挤的客户。",
"Discreet crew. They saw nothing, on every voyage."=>"嘴严的船员，每次航行都什么也没看见。",
"Furniture for the decks, delivered without a manifest."=>"甲板家具，无舱单直送。",
"A donation to the right people. Your record is tidied accordingly."=>"向对的人献上一笔捐款，你的案底自然会被收拾干净。",
"A period of quiet, arranged in advance."=>"一段提前打点好的清净时光。",
"The road is cleared for you, as it would be for any visiting dignitary."=>"道路将为你清空，规格堪比来访政要。",
"Large, polite and very hard to get past."=>"身材魁梧、彬彬有礼，且极难突破。",
"A professional detail. They never ask why."=>"专业安保小队，从不问为什么。",
"Former employers unnamed. References unavailable."=>"前雇主不便透露，履历无从查证。",
"For the client whose collection keeps growing."=>"献给藏车不断扩充的客户。",
"Security is visible. The paperwork is not."=>"安保清晰可见，文书无迹可寻。",
"Improvements, fitted without a planning application."=>"房屋升级改造，无需报建审批。",
"Trained to clean everything and remember nothing."=>"受过专业训练：打扫干净一切，什么都不记住。",
"Meals at any hour. Questions at none."=>"随时供餐，绝不多问。",
"Staff with references we did not check."=>"我们刻意没做背调的员工。",
"No curious neighbours. What you keep inside is your business."=>"没有爱打听的邻居，里面停什么全凭你做主。",
"Low mileage. Any earlier mileage is not discussed."=>"低里程车况，之前的里程一概不谈。",
"Light, quick, and easy to lose in traffic."=>"轻巧迅捷，极易在车流中甩掉追踪。",
"Nobody looks twice at a working vehicle. That is rather the point."=>"没人会多看工具车一眼，这正是妙处所在。",
"Moored where you like. Logged nowhere."=>"随处停泊，无迹可查。",
"For clients who find the roads tiresome."=>"献给厌倦地面道路的客户。",
"For clients who would rather not queue at the airport."=>"献给不想在机场排队的客户。",
"Available on request. Requests are not recorded."=>"按需供应，呼叫概不留痕。",
"A garage with its own map blip and roller door. Vehicles you buy park in your garages."=>"带有专属地图标记和卷帘门的车库。你购买的载具将停放在你的车库中。",
"Northern Airfield & Hangar holds one of each model."=>"北方机场与机库每种型号可存放一架。",
"This aircraft is too large for the hangar."=>"该飞行器体积过大，无法停入机库。",
"A car. It parks in a free spot in one of your garages and shows in My Vehicles at once."=>"汽车。购买后会停入你车库的空余车位，并立即显示在“我的载具”中。",
"A motorcycle or bicycle. It parks in a free spot in one of your garages and shows in My Vehicles at once."=>"摩托车或自行车。购买后会停入你车库的空余车位，并立即显示在“我的载具”中。",
"A truck, van or service vehicle. It parks in a free spot in one of your garages and shows in My Vehicles at once."=>"卡车、厢式货车或特种车。购买后会停入你车库的空余车位，并立即显示在“我的载具”中。",
"A boat. It parks in a free spot in one of your garages and shows in My Vehicles at once."=>"船只。购买后会停入你车库的空余车位，并立即显示在“我的载具”中。",
"You can make it private from this page once you own it."=>"拥有后可在本页将其设为私密场所。",
"Weapon"=>"武器",
"pistol"=>"手枪",
"submachine gun"=>"冲锋枪",
"carbine rifle"=>"卡宾步枪",
"Wage"=>"日薪",
"Wages"=>"总日薪",
"Guard 1"=>"保镖 1",
"Guard 2"=>"保镖 2",
"Guard 3"=>"保镖 3",
"Hire a doorman"=>"雇佣门卫",
"Hire a security detail"=>"雇佣安保小队",
"Hire a private contractor"=>"雇佣私人武装承包商",
"Your bodyguards"=>"你的保镖",
"Your people on the payroll. Tell them to wait here or to follow you, or dismiss one. Their wages are taken from your money at midnight, game time."=>"你在编的保镖团队。可命令他们原地待命、跟随你或予以遣散。日薪将于每天游戏时间午夜自动扣除。",
"You have no bodyguards. Hire one from this list."=>"你目前没有雇佣保镖，可在本列表中雇佣。",
"Your bodyguards wait here."=>"你的保镖将在原地待命。",
"Your bodyguards follow you."=>"你的保镖将跟随你行动。",
"Street vehicles only at Vice Dock. Vehicles in My Vehicles cannot be parked here."=>"罪恶港仅限停放街头车辆，“我的载具”中的车辆不可停放在此。",
"Adds 50 bays to your parking lot, up to 100."=>"为你的停车场增加 50 个车位（最多 100 个）。",
"Coverage paused. Set a main home to resume at no charge."=>"保障已暂停，请先设置一处主住宅即可免费恢复。",
"You are aboard. Going ashore takes you to the Dalton Island jetties."=>"你正在船上。上岸将把你送往道尔顿岛码头。",
"She waits where you left her. The captain is at the helm; lifts take you below."=>"邮轮停在原地等候。船长正在掌舵，乘坐电梯可前往下层甲板。",
"Hold Y near the helm, deck 4 lifts or deck 3 stores to use your shared home stash."=>"在舵台、4 层电梯或 3 层储藏室附近长按 △ 可使用共享住宅储物点。",
"Waiting for garage confirmation."=>"等待车库确认中。",
"Permanent removal. No refund. Choose Keep to cancel."=>"永久移除且不退款。选择“保留”以取消。",
"Refresh to see eligible vehicles. Move away from the garage first."=>"请先离开车库附近，再刷新查看可管理车辆。",
"Add 50 bays free"=>"免费扩建 50 个车位",
"Hold Y   Have a meal"=>"按住 △   用餐",
"You had a meal. Health restored."=>"已用餐，生命值已恢复。",
"Hold Y   Have a drink"=>"按住 △   喝一杯",
"You had a drink. Health restored."=>"已饮用，生命值已恢复。",
"Hold Y   Have a coffee"=>"按住 △   喝咖啡",
"You had a coffee. Health restored."=>"已喝咖啡，生命值已恢复。",
"Hold Y   Get ready"=>"按住 △   整理仪容",
"You are ready."=>"已整理完毕。",
"Hold Y   Tidy up"=>"按住 △   收拾整理",
"You got up."=>"已起身。",
"Game saved."=>"游戏已保存。",
"Nothing bought yet."=>"尚未购买任何物品。",
"Wait for your save to load."=>"请等待存档加载完成。",
"The house is unavailable. Try again in a moment."=>"该住宅暂不可用，请稍后再试。",
"Northern Airfield is yours. You can now buy aircraft."=>"北方机场现已归你所有，现在可以购买飞行器了。",
"Your helicopter has landed. Hold Y within 15 m to board."=>"你的直升机已降落，15 米内长按 △ 登机。",
"The helicopter has landed."=>"直升机已降落。",
"Hold Y   Board the helicopter"=>"按住 △   登上直升机",
"Landed. Press Y to get out."=>"已降落，按 △ 下机。",
"Helicopter pickup cancelled."=>"直升机接送已取消。",
"Helicopter service unavailable."=>"直升机服务暂不可用。",
"Set a waypoint at least 100 m away."=>"请设置至少 100 米外的导航点。",
"Go outside on foot to call the helicopter."=>"请步行到室外开阔处呼叫直升机。",
"Looking for a clear helicopter pickup point."=>"正在寻找空旷的直升机接送点。",
"Your helicopter is coming in to land."=>"你的直升机正在进场降落。",
"Step away from the landing area"=>"请远离降落区域",
"PandaMed Platinum   Emergency team inbound."=>"PandaMed 白金救援   急救小队正在赶来。",
"PandaMed   Armed medics inbound."=>"PandaMed   武装医护小队正在赶来。",
"PandaMed   Evacuating to your main home"=>"PandaMed   正在护送你撤离回主住宅",
"PandaMed   Your flight is ready. Boarding now."=>"PandaMed   救援专机就绪，正在登机。",
"The road is open again."=>"道路已恢复正常通行。",
"Nothing done. Wait until the game has loaded."=>"未执行操作，请等待游戏加载完成。",
_=>return None})}

fn extra_exact(s: &str) -> Option<&'static str> {
    Some(match s {
"Group classes"=>"团体课程",
"Sell passes for group classes."=>"出售团体课程通行证。",
"Personal training"=>"私教课程",
"Offer one-on-one coaching."=>"提供一对一私人健身指导。",
"Coffee refills"=>"咖啡续杯",
"Sell refill passes for morning coffee."=>"出售晨间咖啡无限续杯券。",
"Lunch specials"=>"午市特惠",
"Pair sandwiches with a cold drink."=>"三明治搭配冷饮组合销售。",
"Accessory bundles"=>"配件套装",
"Sell cases and chargers together."=>"将手机壳与充电器打包销售。",
"Repair contracts"=>"维修合约",
"Take on repairs for local businesses."=>"承接周边商户的设备维修业务。",
"Trade-ins"=>"以旧换新",
"Resell refurbished electronics."=>"翻新并转售二手电子产品。",
"Home installation"=>"上门安装",
"Offer delivery and home setup."=>"提供送货及上门安装调试服务。",
"Cold storage"=>"冷链仓储",
"Keep more stock chilled."=>"扩充冷藏库存容量。",
"Special orders"=>"特别订购",
"Source rare bottles on request."=>"按客户需求代购稀有酒款。",
"Breakfast specials"=>"早餐特惠",
"Pair breakfast sandwiches with coffee."=>"早餐三明治搭配现煮咖啡。",
"Catering orders"=>"团餐外送",
"Supply lunches for local offices."=>"为附近写字楼提供午餐配送。",
"Hair care products"=>"护发用品",
"Sell shampoo and conditioner to regulars."=>"向老顾客销售洗发水与护发素。",
"Bridal packages"=>"新娘套餐",
"Book styling appointments for wedding parties."=>"承接婚礼团队的造型预约。",
"Pastry counter"=>"糕点柜台",
"pastry counter"=>"糕点柜台",
"Sells pastries with the coffee."=>"配合咖啡同步售卖新鲜糕点。",
"Opens two hours longer."=>"每日延长营业两小时。",
"Longer opening hours"=>"延长营业时间",
"Second wash bay"=>"第二洗车位",
"Washes two cars at once."=>"可同时清洗两辆汽车。",
"Detailing service"=>"精洗美容",
"Cleans cars inside as well."=>"增加车内深度清洁服务。",
"Terrace seating"=>"露台座位",
"Tables on the waterside terrace."=>"在水景露台增设餐桌。",
"Happy hour"=>"欢乐时光",
"Cheap drinks at six, more guests all night."=>"晚六点特价酒水，全晚客流倍增。",
"Live music nights"=>"现场音乐之夜",
"A band on Friday and Saturday."=>"周五与周六邀请乐队驻场演出。",
"Seafood kitchen"=>"海鲜厨房",
"Serves food from the catch."=>"供应每日现捕海鲜餐点。",
"Second lift"=>"第二举升机",
"Works on two cars at once."=>"可同时维修改装两辆汽车。",
"Paint booth"=>"喷漆房",
"paint booth"=>"喷漆房",
"Paints cars in house."=>"店内置备独立汽车喷漆间。",
"Guest DJs"=>"客座 DJ",
"guest djs"=>"客座 DJ",
"A known DJ every weekend."=>"每周末邀请知名 DJ 驻场打碟。",
"vip tables"=>"VIP 卡座",
"Bottle service at reserved tables."=>"预留卡座提供整瓶洋酒专属服务。",
"Second stage"=>"第二舞台",
"A second stage in the back room."=>"在后厅增设第二演出舞台。",
"Champagne room"=>"香槟包厢",
"A private room for big spenders."=>"为高消费客户准备的私密包厢。",
"Night safe"=>"夜间保险箱",
"night safe"=>"夜间保险箱",
"Bulk supplier"=>"批量供应商",
"Premium product"=>"高端品质",
"Bigger stockroom"=>"扩容库房",
"an upgrade"=>"升级项",
"installed"=>"已安装",
"Another purchase is in progress. Try again in a moment."=>"另一笔交易正在处理中，请稍后再试。",
"Any home."=>"任意住宅。",
"Upper and luxury homes only."=>"仅限高档住宅与豪宅。",
"This pet stays in place and is kept passive."=>"该宠物会待在原位，保持温顺状态。",
"Switch pets you own for free."=>"已拥有的宠物可免费切换。",
"Currently unavailable. No orders taken."=>"当前暂不可用，不接受订单。",
"Switch"=>"切换",
"Buy an eligible home to place this pet."=>"请先购买符合条件的住宅以安置此宠物。",
"Another pet order is pending."=>"另一笔宠物订单正在处理中。",
"Pet care is unavailable. No payment taken."=>"宠物服务暂不可用，未扣款。",
"a home pet"=>"住宅宠物",
"the perch"=>"鸟架",
"the small pet spot"=>"小型宠物位",
"the dog spot"=>"犬类宠物位",
"the reptile spot"=>"爬宠位",
"the large pet spot"=>"大型宠物位",
"Summary"=>"总览",
"Supplies"=>"原料",
"Stock"=>"库存",
"Fill supplies"=>"补满原料",
"Full"=>"已满",
"Bought"=>"已购",
"After buying"=>"购买后",
"Equipment"=>"设备",
"Staff"=>"员工",
"Security"=>"安保",
"Your operations, their stock, your load and the money owed to you."=>"查看旗下产业、当前库存、随身货物与待结欠款。",
"Your operations are not ready. Try again in a moment."=>"产业系统尚未就绪，请稍后再试。",
"Vault busy. Try again in a moment."=>"金库繁忙，请稍后再试。",
"An operation is busy. Try again in a moment."=>"产业正在处理中，请稍后再试。",
"No stock to sell at your operations."=>"旗下产业暂无可供出售的库存。",
"Step away from the stock pile before selling."=>"请先离开货堆再进行出售。",
"Collect the cash in your island safe first."=>"请先收取海岛保险箱中的现金。",
"Wait for the last delivery to reach the island."=>"请等待上一批货物送达海岛。",
"Deposit refused. Cash stays in the vault."=>"存款被拒绝，现金仍留在金库内。",
"Your bag is full. Nothing was loaded."=>"背包已满，未能装货。",
"Not done: your Stash Bag is in a vehicle and could not be moved back to you."=>"未能完成：你的藏匿包留在载具内，无法取回。",
"Not sold: you carry nothing."=>"未能出售：你身上没有携带货物。",
"Getting a Stash Bag."=>"正在领取藏匿包。",
"Paying in the money you are owed."=>"正在结清待付欠款。",
"Someone talked: the police are looking."=>"走漏风声：警方正在搜寻你。",
"bags of weed"=>"袋大麻",
"bag of weed"=>"袋大麻",
"half bricks of cocaine"=>"半砖可卡因",
"half brick of cocaine"=>"半砖可卡因",
"bags of ecstasy"=>"袋摇头丸",
"bag of ecstasy"=>"袋摇头丸",
"kilos of cocaine"=>"公斤可卡因",
"kilo of cocaine"=>"公斤可卡因",
"bottles of cannabis vape oil"=>"瓶大麻电子烟油",
"bottle of cannabis vape oil"=>"瓶大麻电子烟油",
"skimmed bricks of cocaine"=>"克扣砖装可卡因",
"skimmed brick of cocaine"=>"克扣砖装可卡因",
"nothing carried"=>"未携带货物",
"holds more"=>"容量提升",
"no raids"=>"免疫突袭",
"no raids, half the heat at a sale"=>"免疫突袭，出售时通缉热度减半",
"Item"=>"商品",
"Stored"=>"已存",
"Left / Right  Items     Up / Down  Departments"=>"方向左/右  切换商品     方向上/下  切换分类",
"Arrows   Enter (A)   Backspace (B)   X   F (Y)"=>"方向键  Enter(×)  Backspace(○)  □  F(△)",
"WASD move, Tab/Q turn, arrows lift or choose, mouse look"=>"WASD 移动，Tab/Q 旋转，方向键 升降/选择，鼠标 视角",
"Enter (A), Backspace (B), X, F (Y), Ctrl (LS), C (RS)"=>"Enter(×)，Backspace(○)，□，F(△)，Ctrl(L3)，C(R3)",
"B / Backspace   Put phone away"=>"○ / Backspace   收起手机",
"D-Pad L/R"=>"方向左/右",
"D-Pad U/D"=>"方向上/下",
"LB / RB"=>"L1 / R1",
"LS Click"=>"L3",
"RS Click"=>"R3",
"LS"=>"左摇杆",
"RS"=>"右摇杆",
"Change scope"=>"切换范围",
"Confirm"=>"确认",
"Cancel"=>"取消",
"Rotate"=>"旋转",
"Turn 15°"=>"旋转 15°",
"Snap grid"=>"网格吸附",
"Place"=>"摆放",
"Height"=>"高度",
"On floor"=>"贴地",
"Buy & place"=>"购买并摆放",
"Catalog"=>"目录",
"Exit"=>"退出",
"Browse"=>"浏览",
"Restore"=>"恢复",
"Reset"=>"重置",
"Hide"=>"隐藏",
"Retrieve free"=>"免费取出",
"Move"=>"移动",
"Store"=>"收起",
"Look"=>"视角",
"PandaMart Home"=>"PandaMart 家居",
"Confirming payment..."=>"正在确认付款…",
"Reset this home?"=>"重置此住宅家具？",
"Reset this item?"=>"重置此件家具？",
"Purchased pieces return to storage. You keep everything you paid for."=>"已购家具将退回仓库，保留你的所有已购物品。",
"Ready"=>"就绪",
"Waiting for furniture..."=>"正在加载家具…",
"Grid 25 cm / 15 deg"=>"网格 25 厘米 / 15°",
"A  Retrieve free    X  Preview new"=>"×  免费取出    □  预览新品",
"A  Move owned    X  Preview new"=>"×  移动已有    □  预览新品",
"A  Preview"=>"×  预览",
"Choose a position."=>"请选择摆放位置。",
"Stay on the gym lawn."=>"请留在健身房草坪范围内。",
"Move away from your feet."=>"请离你的脚边远一点。",
"Leave room to exercise."=>"请为锻炼器械留出足够空间。",
"Check the floor and ceiling."=>"请检查地面与天花板高度。",
"Another piece is here."=>"此处已有其他家具。",
"Enter the home first."=>"请先进入住宅。",
"Keep this piece in the room."=>"请将家具保持在房间内。",
"Keep the entrance clear."=>"请勿堵塞门口通道。",
"Waiting for the floor."=>"正在等待地面加载。",
"Find a level floor."=>"请寻找平整地面。",
"Keep every corner on the floor."=>"请确保四个角都落在地面上。",
"Something is in the way."=>"前方有障碍物阻挡。",
"Keep the furniture clear of walls."=>"请与墙面保持距离。",
"No movable pieces in this room."=>"此房间没有可移动的家具。",
"Hidden at this home"=>"已在此住宅隐藏",
"Original decor"=>"原装摆设",
"In storage"=>"已在仓库",
"Exercise station"=>"健身设施",
"Store a piece to make room first."=>"请先收起一件家具以腾出空间。",
"Stand closer to this piece before moving it."=>"请靠近该家具后再移动。",
"No room for another copy."=>"没有足够空间再放一件。",
"Stand clear of the original furniture first."=>"请先远离原装家具位置。",
"Make space at the original spot first."=>"请先腾出原位置空间。",
"Reset. Save your game to keep the change."=>"已重置，请保存游戏以保留更改。",
"Open the catalog inside your mansion."=>"请在你的豪宅室内打开目录。",
"Hidden. Press A to restore it."=>"已隐藏，按 × 恢复。",
"Cannot save another change at this home."=>"此住宅无法保存更多更改。",
"Clear the original spot first."=>"请先清理原位置。",
"Restored to its original spot."=>"已恢复至原位置。",
"Press A to take this out of storage."=>"按 × 从仓库取出。",
"Bed stored. Press A to put it back before sleeping."=>"床铺已收起，按 × 放回后方可睡觉。",
"In storage. Press A to put it back."=>"在仓库中，按 × 放回。",
"Storage is full. The item is still in place."=>"仓库已满，家具仍留在原位。",
"Storage is full."=>"仓库已满。",
"Your account is unavailable."=>"账户当前不可用。",
"home furniture"=>"住宅家具",
"Unable to save the placement."=>"无法保存摆放位置。",
"Placed. Save your game to keep the change."=>"已摆放，请保存游戏以保留更改。",
"Furniture failed to load. Try again."=>"家具加载失败，请重试。",
"Furniture disappeared. Try again."=>"家具意外消失，请重试。",
"Reopen Pandakea inside your home to choose this item."=>"请在住宅内重新打开 Pandakea 以选择此商品。",
"Enter your home and finish any workout before editing."=>"请进入住宅并结束锻炼后再编辑。",
"This item is no longer loaded."=>"该物品已卸载。",
"Furniture took too long to load. Try again."=>"家具加载超时，请重试。",
"Payment could not be confirmed."=>"未能确认付款。",
"35 lb kettlebell"=>"35 磅壶铃",
"Weight bench"=>"卧推凳",
"Area rug"=>"大块地毯",
"Flowers"=>"鲜花",
"Large flowers"=>"大型花卉",
"Bougainvillea"=>"三角梅",
"Palm"=>"棕榈盆栽",
"Mansion"=>"海岛豪宅",
"Helipad"=>"直升机停机坪",
"Private dock"=>"私人码头",
"Roving security"=>"巡逻安保",
"Workout area"=>"户外健身区",
"The island is not for sale."=>"该海岛当前不出售。",
"Buy the island first."=>"请先购买海岛。",
"Workout equipment is unavailable."=>"健身器械暂不可用。",
"Your helipad is southwest of the island marker."=>"停机坪位于海岛标记的西南侧。",
"Helipad marked."=>"已标记停机坪。",
"The clearing is 31 m south of the island marker."=>"空地位于海岛标记以南 31 米处。",
"Southern clearing marked."=>"已标记南侧空地。",
"Start with a private island and a landing clearing. Buy the mansion, helipad, dock and roving security to unlock the vault and stock sales. The outdoor gym is optional."=>"从私人海岛与降落空地起步。购买豪宅、停机坪、码头与巡逻安保后解锁步入式金库与货物销售。户外健身区为可选项目。",
"In transit"=>"运送中",
"No stock"=>"暂无库存",
"Buy the island, mansion, dock, helipad and security first."=>"请先购买海岛、豪宅、码头、停机坪与安保。",
"Counting the cash."=>"正在清点现金。",
"Payment busy. Try again in a moment."=>"支付繁忙，请稍后再试。",
"The vault is empty. Cash is on the way."=>"金库是空的，现金正在运送途中。",
"The vault is empty."=>"金库是空的。",
"Release Y to collect from the vault."=>"松开 △ 从金库取款。",
"Waiting for your business deposit."=>"正在等待企业打款。",
"Waiting for the bank."=>"正在等待银行确认。",
"Cruise ship"=>"邮轮",
"cruise ship"=>"邮轮",
"the cruise ship"=>"邮轮",
"A 300 m cruise ship with a captain. Choose a place on this page and he sails her there, or drive her yourself from the helm. A few steps from the helm, hold Y to go below: the cabins, deck 4, the sun deck, the pool deck and the helipad. She waits in open water south of Fisher Island."=>"一艘 300 米长的配备船长邮轮。在本页选择目的地即可由船长自动航行，也可在舵台亲自驾驶。距舵台几步远按住 △ 可前往下层：客舱、4 层甲板、阳光甲板、泳池甲板与停机坪。邮轮停泊在费舍尔岛以南开阔海域。",
"Buy the cruise ship first."=>"请先购买邮轮。",
"Go aboard first. The captain is on the top deck."=>"请先登船，船长在顶层甲板上。",
"Leave the helm first: press Y at the wheel."=>"请先离开舵台：在舵轮处按 △。",
"Wait for the harbour pilot to finish."=>"请等待引航员操作完成。",
"The captain is checking your waypoint."=>"船长正在核查你的导航点。",
"Gym equipment unavailable this session."=>"本次游玩健身器械暂不可用。",
"This upgrade requires the walkable cruise ship."=>"此升级需要可行走的邮轮。",
"Taking you aboard your cruise ship."=>"正在带你登上邮轮。",
"Taking you ashore."=>"正在带你上岸。",
"the cabins"=>"客舱",
"deck 4"=>"4 层甲板",
"the sun deck"=>"阳光甲板",
"the sun deck's after end"=>"阳光甲板船尾",
"the helipad"=>"停机坪",
"the stairs deck"=>"楼梯甲板",
"the sun deck's north side"=>"阳光甲板北侧",
"Ship Sun Deck"=>"邮轮阳光甲板",
"Mark a spot on the map. The captain will sail there while you walk around the ship. Near shore he can stop up to 300 m from your mark. To change course, move the waypoint and select this again."=>"在地图上标记一点，船长会在你在船上自由活动时驶往该处。近岸时可能停在距标记 300 米内的水域。如需改航，移动标记点后重新选择即可。",
"The captain sails the ship there at 12 m/s, keeping to open water. Stay on deck or go below. Select it again under way to skip to the arrival."=>"船长将以 12 米/秒沿开阔海域驶往目的地。你可留在甲板或前往下层。航行途中再次选择可跳过航程直接抵达。",
"She stops east of the island's causeway, about 1 km from the marina."=>"邮轮会停泊在岛屿堤道以东约 1 公里处。",
"He sails to the deep water off the city's east shore; from there a harbour pilot takes her in, with a short fade, to the basin beside the docked cruise ship. Leaving, the pilot takes her out the same way."=>"船长将驶至城市东岸外深水区，由引航员接手经短暂黑屏驶入邮轮旁港池；离港时亦由引航员原路引出。",
"Hold Y   Take the helm"=>"按住 △   接手掌舵",
"Hold Y   Go ashore"=>"按住 △   上岸",
"Hold Y   Go below"=>"按住 △   前往下层",
"Hold Y   Go to your terrace"=>"按住 △   前往私人露台",
"Hold Y   Up to your ship's deck"=>"按住 △   返回顶层甲板",
"Lift to the cabins"=>"乘电梯前往客舱",
"the deck"=>"甲板",
"The ship is unavailable. Try boarding from the cruise terminal."=>"邮轮暂不可用，请尝试从邮轮码头登船。",
"Choose a waypoint in open water."=>"请在开阔水域设置导航点。",
"The captain is sailing to your waypoint."=>"船长正在驶向你的导航点。",
"The captain has anchored at the end of your route."=>"船长已在航线终点抛锚。",
"Aircraft cannot use a road garage or valet. Use the hangar at Northern Airfield."=>"飞行器无法使用普通车库或代客泊车，请使用北部机场机库。",
"View hangar"=>"查看机库",
"Your hangar is empty. Buy a plane or helicopter under Vehicles."=>"机库为空。请在“载具”分类下购买飞机或直升机。",
"Store one of each eligible plane or helicopter. Request free pickup on foot at the Northern Airfield marker. Includes runway access at Vice City Airport."=>"每种符合条件的飞机或直升机可各停放一架。步行至北部机场标记点可免费召唤提机，含罪恶城机场跑道使用权。",
"A car"=>"一辆汽车",
"A motorcycle or bicycle"=>"一辆摩托车或自行车",
"A truck, van or service vehicle"=>"一辆卡车、厢货或工程车",
"A boat"=>"一艘船艇",
"You already own the airfield."=>"你已拥有该机场。",
"This aircraft cannot use the hangar."=>"该飞行器无法停入机库。",
"Buy the airfield before buying an aircraft."=>"请先购买机场再购置飞行器。",
"This aircraft is already in your hangar."=>"该飞行器已在你的机库中。",
"Your save changed during the purchase."=>"购买期间存档已变更。",
"Aircraft pickup is unavailable. Try again later."=>"提机服务暂不可用，请稍后再试。",
"The aircraft pad is blocked. Try again when it is clear."=>"停机坪被占用，请清理后重试。",
"Another aircraft request is in progress."=>"另一项提机请求正在处理中。",
"That aircraft is already out of the hangar."=>"该飞行器已出库。",
"Stand on foot at the Northern Airfield map icon."=>"请步行站到北部机场地图标记处。",
"Choose an aircraft from your hangar."=>"请从机库选择一架飞行器。",
"Checking the aircraft pad."=>"正在检查停机坪。",
"Check the aircraft pad. Pickup could not be confirmed."=>"请检查停机坪，未能确认提机。",
"Check the pad. Aircraft position could not be confirmed."=>"请检查停机坪，未能确认飞行器位置。",
"Your aircraft is on the pad."=>"你的飞行器已停在停机坪上。",
"Bay"=>"车位",
"Model"=>"车型",
"Plate"=>"车牌",
"Search"=>"搜索",
"Sort by"=>"排序方式",
"No plate"=>"无车牌",
"You do not own the parking lot."=>"你尚未拥有该停车场。",
"No vehicles parked. Stop a street vehicle at Vice Dock and hold Y."=>"暂无停放车辆。将街头车辆停至罪恶港后按住 △ 即可入库。",
"B erases. Down shows the results."=>"○ 删除字符。方向下查看结果。",
"Left or right to choose. A adds a letter or digit. B erases."=>"方向左/右选择，× 添加字符，○ 删除。",
"A changes the order. Up to search."=>"× 切换排序，方向上返回搜索。",
"A removes the mark. LB or RB jumps 8."=>"× 取消标记，L1 / R1 翻跳 8 项。",
"A marks the bay on the map. LB or RB jumps 8."=>"× 在地图标记车位，L1 / R1 翻跳 8 项。",
"Street vehicle"=>"街头载具",
"That vehicle is no longer in this bay."=>"该车位已无此车辆。",
"50 bays. Parked vehicles keep their paint, parts and plate."=>"50 个车位。停放车辆将完整保留涂装、改装件与车牌。",
"To park: drive in, stop and hold Y."=>"停车方式：驶入停稳后按住 △。",
"To take a vehicle out: get in it."=>"取车方式：直接上车驶离。",
"Buy the parking lot first."=>"请先购买停车场。",
"Street vehicles only. This vehicle stays in My Vehicles."=>"仅限街头车辆。此车保留在“我的载具”中。",
"Hold Y   Park this vehicle here"=>"按住 △   将此车停放于此",
"Get in a vehicle to park it here."=>"请先上车再停入此处。",
"Drive into your parking lot to park."=>"请驶入停车场后再停车。",
"Boats and aircraft cannot be parked here."=>"船艇与飞行器无法停入此处。",
"Not parked. Save the game once, then park here."=>"未能停车：请先保存一次游戏后再试。",
"Not parked. The vehicle could not be read."=>"未能停车：无法读取该车辆数据。",
"Not parked. Only vehicles you do not own can be parked. This one stays in My Vehicles."=>"未能停车：仅限非自有街头车辆，此车保留在“我的载具”中。",
"Not parked. This vehicle is registered, but its record was not found. Nothing changed."=>"未能停车：该车已登记但未找到记录，未作更改。",
"No free garage spot to return this car to. Free one first."=>"车库没有空位放回此车，请先腾出车位。",
"Not parked. Empty the trunk first: the parking lot does not keep what is in a trunk."=>"未能停车：请先清空后备箱，停车场不会保存后备箱物品。",
"Not parked. The parking lot's file could not be written. Nothing changed."=>"未能停车：无法写入停车场存档文件，未作更改。",
"Not parked. The game kept the vehicle registered. Nothing changed."=>"未能停车：游戏保留了车辆登记状态，未作更改。",
"Taken out of the parking lot."=>"已从停车场驶出。",
"Taken out. Your garages are full, so it is not stored anywhere. Park it here again or free a garage spot."=>"已取出，但车库已满未能自动存库，请重新停放或腾出车位。",
"Taken out, but the game did not register it again. It is not stored anywhere."=>"已取出，但游戏未能重新登记，车辆暂未存入车库。",
"Taken out of the parking lot. It is registered to you again."=>"已从停车场取出，现已重新登记至你名下。",
"Taken out of the parking lot. It is in My Vehicles again, under Garage."=>"已从停车场取出，现已回到“我的载具 → 车库”。",
"PandaMart"=>"PandaMart",
"Dividends are disabled."=>"分红已停用。",
"Privacy"=>"隐私设置",
"Private"=>"私密",
"Open it to everyone"=>"向所有人开放",
"Open"=>"开放",
"Make it private"=>"设为私密",
"Startup check failed. Close the game and restart with only PandaMart enabled. Check phonemod.log."=>"启动检查失败。请关闭游戏并仅启用 PandaMart 重试，详情见 phonemod.log。",
"Businesses are not ready yet. Try again in a moment."=>"商铺系统尚未就绪，请稍后再试。",
"Not a business."=>"不是有效的商铺。",
"Welcome back, Chairman. You already own PandaMart."=>"欢迎回来，董事长。你已拥有 PandaMart。",
"PandaMart payment is already processing. Please wait."=>"PandaMart 收购付款正在处理中，请稍候。",
"Collection paused until BuckMe confirms the last deposit."=>"已暂停收款，等待 BuckMe 确认上一笔存款。",
"Verifying payment."=>"正在核验付款。",
"Wait for payment to finish before saving or quitting."=>"请等待付款完成后再存档或退出。",
"Keys bar"=>"群岛酒吧",
"Arms & Atelier"=>"军火与高定工坊",
"Jason"=>"杰森",
"Lucia"=>"露西娅",
"Both"=>"双方通用",
"Ammo"=>"弹药",
"Unavailable in this game."=>"当前游戏版本暂不可用。",
"Inventory not ready."=>"背包尚未就绪。",
"Unavailable weapon."=>"不可用的武器。",
"Cannot verify inventory."=>"无法校验背包。",
"You need a compatible firearm."=>"你需要先拥有对应的枪械。",
"No room for the full pack."=>"空间不足，无法装下整组弹药。",
"Already owned."=>"已拥有。",
"Wardrobe delivery unavailable."=>"衣柜配送暂不可用。",
"Delivery unavailable."=>"配送暂不可用。",
"Delivery failed. No charge."=>"交付失败，未扣款。",
"In your wardrobe"=>"已送入衣柜",
"Purchased"=>"已购买",
"Order cancelled. Payment returned."=>"订单已取消，款项已退还。",
"Dealer unavailable. Finish other interactions first."=>"商人暂不可用，请先结束其他交互。",
"Returning payment..."=>"正在退款…",
"Processing payment..."=>"正在处理付款…",
"Checking delivery..."=>"正在核验交付…",
"Wait until your game has loaded."=>"请等待游戏加载完成。",
"Finish your current ride first."=>"请先结束当前乘车。",
"The dealer is unavailable right now."=>"商人目前不可用。",
"Move closer to a road and call again."=>"请靠近道路后重新呼叫。",
"No dealer available."=>"暂无可用商人。",
"Dealer dispatch timed out."=>"商人调度超时。",
"Dealer dismissed."=>"已遣散商人。",
"No truck available."=>"暂无可用货车。",
"The dealer has left."=>"商人已离开。",
"No clear lane. Try another street."=>"车道受阻，请换一条街道重试。",
"The dealer is unavailable."=>"商人不可用。",
"The dealer left the truck."=>"商人已离开货车。",
"The dealer cannot reach you. Try another street."=>"商人无法抵达你的位置，请换一条街道。",
"The dealer is here. Walk up to the cab."=>"商人已抵达，请步行前往驾驶室。",
"The dealer could not stop here."=>"商人无法在此处停靠。",
"Your dealer is on the way."=>"你的商人正在赶来。",
"Dealer dispatch interrupted."=>"商人调度已中断。",
"Pistols"=>"手枪",
"Revolvers"=>"左轮手枪",
"SMGs"=>"冲锋枪",
"Shotguns"=>"霰弹枪",
"Rifles"=>"步枪",
"Snipers"=>"狙击步枪",
"Heavy"=>"重武器",
"Throwables"=>"投掷物",
"Melee"=>"近战武器",
"Molotov"=>"燃烧瓶",
"Flash Grenade"=>"闪光弹",
"Frag Grenade"=>"破片手雷",
"Sticky Bomb"=>"粘性炸弹",
"Pool Cue"=>"台球杆",
"Claw Hammer"=>"羊角锤",
"Baseball Bat"=>"棒球棒",
"Pipe Wrench"=>"管钳",
"Brass Knuckles"=>"指虎",
"Switchblade"=>"弹簧刀",
"Hunting Knife"=>"猎刀",
"Machete"=>"砍刀",
"Pistol rounds"=>"手枪弹药",
"Revolver rounds"=>"左轮弹药",
"SMG rounds"=>"冲锋枪弹药",
"Shotgun shells"=>"霰弹",
"Rifle rounds"=>"步枪弹药",
"Sniper rounds"=>"狙击弹药",
"Suit jackets"=>"西装外套",
"Suit trousers"=>"西装长裤",
"Shirts"=>"衬衫",
"Dress shoes"=>"礼服鞋",
"Watches"=>"腕表",
"Home still loading. Try the door again."=>"住宅仍在加载，请再试一次。",
"Hold Y   Sleep"=>"按住 △   睡觉",
"Hold Y   Eat"=>"按住 △   用餐",
"Hold Y   Shower"=>"按住 △   淋浴",
"Hold Y   Work out"=>"按住 △   锻炼",
"Hold Y   Sleep and save"=>"按住 △   睡觉并保存",
"You had a drink."=>"你喝了一杯。",
"You had a meal."=>"你吃了一顿。",
"You ate. Health restored."=>"已用餐，生命值已恢复。",
"You ate."=>"已用餐。",
"You showered."=>"已洗完澡。",
"Wardrobe unavailable."=>"衣柜暂不可用。",
"Clothing unavailable."=>"服装暂不可用。",
"Hold Y   Use wardrobe"=>"按住 △   打开衣柜",
"Changing clothes..."=>"正在更换服装…",
"Clothing equipped."=>"已换上服装。",
"Could not confirm the change."=>"未能确认更改。",
"No clothing available."=>"暂无可用服装。",
"Pickup area blocked. Looking for another landing spot."=>"接机点受阻，正在寻找其他降落点。",
"Flight cancelled. Returning to the pickup point."=>"飞行已取消，正在返回起飞点。",
"No clear landing zone. Armored pickup requested."=>"无安全降落区域，已呼叫装甲车接应。",
"Helicopter pickup interrupted."=>"直升机接送已中断。",
"Helicopter models unavailable."=>"直升机模型暂不可用。",
"The helicopter is unavailable."=>"直升机暂不可用。",
"Waiting for the helipad to clear"=>"正在等待停机坪清空",
"The helicopter is unavailable. Try again later."=>"直升机暂不可用，请稍后再试。",
"The pickup is unavailable."=>"接送服务暂不可用。",
"The pickup did not respond."=>"接送服务无响应。",
"No pilot is available."=>"暂无可用飞行员。",
"Landing area blocked. Looking for another spot."=>"降落区域受阻，正在寻找其他位置。",
"Waiting for the helicopter to settle."=>"正在等待直升机停稳。",
"Back at the pickup point."=>"已返回接送点。",
"The pilot is no longer at the controls."=>"飞行员已不在驾驶位。",
"Parachute provided. Cancel the flight to return to the pickup point."=>"已配备降落伞。取消飞行可返回起飞点。",
"Taking off. Cancel the flight to return to the pickup point."=>"正在起飞。取消飞行可返回起飞点。",
"Parachute unconfirmed. Stay aboard until landing."=>"未能确认降落伞，请留机至降落。",
"The helicopter pickup expired."=>"直升机接送已超时。",
"Unable to board. Armored pickup requested."=>"无法登机，已呼叫装甲车接应。",
"PandaMed   Retrying your seat."=>"PandaMed   正在重新安排座位。",
"The seat was not available. Hold Y to try again."=>"座位不可用，按住 △ 重试。",
"Flight path blocked. Returning to the pickup point."=>"航线受阻，正在返回起飞点。",
"Route blocked. Looking for a place to land."=>"航路受阻，正在寻找降落地点。",
"Pickup point"=>"接送点",
"PandaMed   Main home"=>"PandaMed   主住宅",
"Waypoint"=>"导航点",
"Looking for a clear landing area."=>"正在寻找空旷降落区域。",
"No clear spot nearby. Widening the landing search."=>"附近无空旷场地，正在扩大搜索范围。",
"the pickup point"=>"接送点",
"your main home"=>"你的主住宅",
"the waypoint"=>"导航点",
"Approach blocked. Looking for another spot."=>"进近路线受阻，正在另寻降落点。",
"PandaMed pickup ended."=>"PandaMed 接送结束。",
"Helicopter service ended."=>"直升机服务结束。",
"The pilot could not board."=>"飞行员无法登机。",
"Landing blocked. Armored pickup requested."=>"降落受阻，已呼叫装甲车接应。",
"Flight complete."=>"飞行完成。",
"You left the helicopter."=>"你已离开直升机。",
"Helicopter unavailable."=>"直升机不可用。",
"No driver is available."=>"暂无可用司机。",
"Go outside on foot to call a driver."=>"请步行至室外呼叫司机。",
"Move closer to a road."=>"请靠近道路。",
"No safe road to the destination."=>"无通往目的地的安全道路。",
"Pickup timed out."=>"接送超时。",
"The driver is unavailable."=>"司机暂不可用。",
"Pickup cancelled."=>"已取消接送。",
"The requested car is unavailable."=>"所选专车暂不可用。",
"The car is unavailable."=>"车辆不可用。",
"No car is available."=>"暂无可用车辆。",
"The driver left the car."=>"司机已离开车辆。",
"You left the car."=>"你已离开车辆。",
"PandaMed   Armored pickup"=>"PandaMed   装甲车接应",
"Destination"=>"目的地",
"The driver cannot reach you. Try another street."=>"司机无法抵达你的位置，请换一条街道。",
"The driver cannot reach your waypoint."=>"司机无法抵达你的导航点。",
"Pickup expired."=>"接送已过期。",
"No passenger seat is free."=>"没有空余乘客座位。",
"Ride ended."=>"行程结束。",
"Ride ended. Get out when the car stops."=>"行程结束，车辆停稳后请下车。",
"PandaMed   Exit the truck when safe."=>"PandaMed   安全时请下车。",
"You have arrived."=>"已抵达目的地。",
"PandaMed Platinum   Armored unit en route."=>"PandaMed 白金救援   装甲小队正在赶来。",
"Your driver is on the way."=>"你的司机正在赶来。",
"PandaMed   Landing unavailable. Armored unit en route."=>"PandaMed   无法降落，装甲小队正在赶来。",
"PandaMed Platinum"=>"PandaMed 白金救援",
"Pay once. At 35% health or less on foot, fresh damage calls six armed medics. Fly home or ride armored if landing is unsafe. Dispatch resets in 90 seconds."=>"一次付费。步行时生命值不高于 35%，再次受伤会呼叫六名武装医护人员。乘直升机回主住宅，无法安全降落则改乘装甲车。冷却 90 秒。",
"Your PandaMed payment is pending."=>"PandaMed 付款正在处理中。",
"You already own PandaMed Platinum."=>"你已拥有 PandaMed 白金救援。",
"Choose an owned home under Homes and make it your main home first."=>"请先在“房产”中选择已拥有住宅并设为主住宅。",
"Save changed. Coverage was not transferred."=>"存档已变更，保障未转移。",
"PandaMed Platinum purchased. Your main home is your recovery address."=>"已购买 PandaMed 白金救援，主住宅即为救援目的地。",
"You need an eligible home. Open Homes to choose one."=>"你需要一处符合条件的住宅，请在“房产”中选择。",
"Open a home below, select Make it your main home, then press Back."=>"打开下方一处住宅，选择“设为主住宅”，再按 ○ 返回。",
"That is not one of your homes."=>"这不是你的住宅。",
"Nothing taken: your accounts are full."=>"未取款：你的账户已满。",
"Check the vehicle and your delivery credits in My Vehicles. Choose Request to confirm."=>"请在“我的载具”中核对车辆与配送额度，选择“请求送达”以确认。",
"Open PandaMart on your phone to call the valet."=>"请在手机上打开 PandaMart 以呼叫代客泊车。",
"This vehicle is no longer in My Vehicles."=>"该车辆已不在“我的载具”中。",
"Wait for garage confirmation."=>"正在等待车库确认。",
"Refresh the parked list first."=>"请先刷新已停放列表。",
"Check the vehicle and choose Keep or Remove."=>"请核对车辆并选择保留或移除。",
"Check the serial. Permanent removal pays no refund."=>"请核对编号，永久移除不予退款。",
"Review the vehicle first."=>"请先查看该车辆信息。",
"This aircraft is not in your hangar."=>"该飞行器不在你的机库中。",
"This listing has no confirmed entrance."=>"该地点暂无已确认的入口。",
"Waypoints are unavailable."=>"导航点暂不可用。",
"Waypoint set."=>"已设置导航点。",
"Could not verify the waypoint. Check your map."=>"未能确认导航点，请查看地图。",
"No free garage spot. Buy a garage or free a space first."=>"没有空余车位，请先购买车库或腾出空间。",
"Wait until you are in the game world."=>"请等待进入游戏世界。",
"This save has no garage the shop can use. Nothing was taken."=>"当前存档没有可用的车库，未扣款。",
"No bank account found. Nothing was taken."=>"未找到银行账户，未扣款。",
"This vehicle is not for sale. Nothing was taken."=>"该载具当前不出售，未扣款。",
"This vehicle cannot be delivered. Nothing was taken."=>"该载具无法配送，未扣款。",
"The game refused the purchase."=>"游戏拒绝了此笔购买。",
"The game refused the purchase. Nothing was taken."=>"游戏拒绝了此笔购买，未扣款。",
"The game did not confirm the garage spot. Check My Vehicles before trying again."=>"游戏未确认车位，重试前请先查看“我的载具”。",
"The game refused the purchase. Look for the vehicle in My Vehicles."=>"游戏拒绝了购买，请在“我的载具”中查看。",
"PandaMed payment unavailable. Nothing was charged."=>"PandaMed 支付不可用，未扣费。",
"Aircraft delivery is unavailable. Nothing was charged."=>"飞行器配送不可用，未扣费。",
"The price is unavailable. Nothing was charged."=>"价格不可用，未扣费。",
"The game did not answer. Try again."=>"游戏未响应，请重试。",
"This save has no second property collection."=>"当前存档不支持第二房产集合。",
"This save has no home list the shop can use. Nothing was taken."=>"当前存档没有可用的住宅列表，未扣款。",
"You already own it."=>"你已拥有。",
"This home is not for sale. Nothing was taken."=>"该住宅不出售，未扣款。",
"You have no bodyguards. Hire one in PandaMart."=>"你目前没有保镖，可在 PandaMart 雇佣。",
"Guards return after the mission."=>"任务结束后保镖将归队。",
"Guards wait ashore."=>"保镖正在岸上等候。",
"Guards wait outside."=>"保镖正在门外等候。",
"He comes to you now."=>"他正在向你赶来。",
"waiting where you left him"=>"在你离开的地方等候",
"with you"=>"随行中",
"on his way"=>"正在赶来",
"off duty until the mission ends"=>"任务结束前暂歇",
"waiting outside"=>"在门外等候",
"waiting ashore"=>"在岸上等候",
"The police are watching again."=>"警方已恢复巡逻警戒。",
"The road is already clear."=>"道路已经畅通。",
"Your wanted level is cleared."=>"你的通缉星级已清除。",
"The road to your marker is clear."=>"前往导航点的道路已清空。",
// Bare labels split on ": " by phoneapp.rs
"Garage spots"=>"车库车位数",
"Vehicles parked"=>"已停放车辆",
"Operations owned"=>"已拥有产业",
"Stock value"=>"库存估值",
"Your load"=>"随身货物",
"Owed to you"=>"待结欠款",
"Earned so far"=>"累计收益",
"Takings waiting"=>"待收收益",
"Accrued dividends"=>"累计分红",
"Aircraft in hangar"=>"机库飞行器",
"Time left"=>"剩余时间",
"Wanted level"=>"通缉等级",
"To your marker"=>"距导航点",
"Processing"=>"处理中",
"Recovery address"=>"救援送达地址",
"Weapon"=>"武器",
"Wage"=>"日薪",
"Wages"=>"日薪",
"Hired"=>"已雇佣",
"Walk-in vault"=>"步入式金库",
"Garage"=>"车库",
"Home"=>"住宅",
"Sail to"=>"驶向",
"To park"=>"停车方式",
"To take a vehicle out"=>"取车方式",
"You own the parking lot"=>"已拥有停车场",
"Not bought"=>"未购买",
"Not done"=>"未完成",
"Not hired"=>"未雇佣",
"Not loaded"=>"未装货",
"Not paid"=>"未付款",
"Not sold"=>"未售出",
"Not stashed"=>"未存入",
"Nothing taken"=>"未取出",
"The road is already clear"=>"前方道路已清空",
"Leave the helm first"=>"请先离开舵台",
"Skipping to the arrival"=>"跳过航程抵达",
"The captain sets course"=>"船长设定航向",
"We have arrived"=>"已抵达",
// Rides / Chauffeur / PandaMed / Air / Water / Wardrobe / Yacht / Staff
"Chauffeur"=>"专车司机",
"PandaMed   Evacuating to your main home"=>"PandaMed 正在撤离至主住宅",
"Pickup interrupted."=>"接送已中断。",
"Hold Y   Board the helicopter"=>"按住 △   登上直升机",
"Hold Y   Have a drink"=>"按住 △   喝一杯",
"Your boat is at the south end of the Panda Key dock."=>"你的船停在熊猫岛码头南端。",
"Could not confirm the boat's position. Check its marker."=>"未能确认船只位置，请查看地图标记。",
"The rooms are tidy."=>"房间已经整洁如新。",
"No takings to collect."=>"暂无可收取的收益。",
// Money / BuckMe / Vault errors (shopmoney.rs & shopvaultpay.rs)
"Not enough money."=>"余额不足。",
"Not enough money"=>"余额不足",
"The game cannot charge this balance."=>"游戏无法从当前余额扣款。",
"Could not verify your bank account."=>"无法验证你的银行账户。",
"Check your cash before continuing. Reload your save."=>"继续前请核对现金余额，或重新读取存档。",
"The game refused the payment. Nothing was taken."=>"游戏拒绝了本次付款，未扣除任何金额。",
"The game refused the payment."=>"游戏拒绝了本次付款。",
"Payments are not ready yet. Try again in a moment."=>"支付系统尚未就绪，请稍后再试。",
"Another payment is in progress. Try again in a moment."=>"另一笔付款正在处理中，请稍后再试。",
"Your BuckMe account is full."=>"你的 BuckMe 账户已满。",
"Could not verify your BuckMe balance. Try again."=>"无法验证你的 BuckMe 余额，请重试。",
"Nothing to pay."=>"无需付款。",
"Your accounts are full."=>"你的所有账户均已满。",
"No verified bank account. Cash stays in the vault."=>"未验证银行账户，现金仍留在金库中。",
"Deposit unconfirmed. Further pickups are on hold."=>"存款未确认，后续收款已暂停。",
"BuckMe is full. Cash stays in the vault."=>"BuckMe 账户已满，现金仍留在金库中。",
"BuckMe could not accept the deposit. Cash stays in the vault."=>"BuckMe 无法接收存款，现金仍留在金库中。",
"Bank refused the deposit. Cash stays in the vault."=>"银行拒绝了存款，现金仍留在金库中。",
        _ => return None,
    })
}

fn translate_lux_name(t: &str) -> Option<String> {
    // Handle "<Item> - <Color/Material>" luxury fashion & watch entries
    if let Some((item, spec)) = t.split_once(" - ") {
        let item_zh = match item {
            "Fitted Suit Jacket" => Some("修身西装外套"),
            "Peaked Lapel Blazer" => Some("枪驳领西装"),
            "Single Breasted Blazer" => Some("单排扣西装"),
            "Loose Linen Pants" => Some("宽松亚麻长裤"),
            "Pants" => Some("西装长裤"),
            "Wide Creased Suit Pants" => Some("阔腿折痕西裤"),
            "Wide Leg Dress Pants" => Some("阔腿礼服裤"),
            "Linen Dress Pants" => Some("亚麻礼服裤"),
            "Slim Fit Long Sleeve Shirt" => Some("修身长袖衬衫"),
            "Didier Sachs Cuban Shirt" => Some("Didier Sachs 古巴领衬衫"),
            "Ferruccio Tucci Cuban Shirt" => Some("Ferruccio Tucci 古巴领衬衫"),
            "Ferruccio Tucci Satin Shirt" => Some("Ferruccio Tucci 缎面衬衫"),
            "Ferruccio Tucci Blouse" => Some("Ferruccio Tucci 衬衫"),
            "Long Sleeve Satin Blouse" => Some("长袖缎面女衬衫"),
            "Oversized Linen Shirt" => Some("宽松亚麻衬衫"),
            "Leather Oxfords" => Some("皮质牛津鞋"),
            "Horsebit Loafers" => Some("马衔扣乐福鞋"),
            "Wingtip Brogues" => Some("翼纹布洛克鞋"),
            "Ankle Strap Stilettos" => Some("绑带细高跟鞋"),
            "Peep Toe Stilettos" => Some("鱼嘴细高跟鞋"),
            "Twisted Strap Stilettos" => Some("扭结细高跟鞋"),
            "Pearl Block Heel Sandals" => Some("珍珠粗跟凉鞋"),
            "Triple Chronograph Watch" => Some("三眼计时腕表"),
            _ if item.starts_with("Crowex ") || item.starts_with("Novak Laurent ") => Some(item),
            _ => None,
        }?;
        let mut sp = spec.to_owned();
        for (en, zh) in [
            ("Black & Gold Jacquard", "黑金提花"),
            ("Black & Gold Chain Print", "黑金链条印花"),
            ("Black & Gold Bib", "黑金胸衬"),
            ("Black, White & Gold", "黑白金"),
            ("Cream & Brown Pinstripe", "奶油棕细条纹"),
            ("Champagne & Clear Acrylic", "香槟透明亚克力"),
            ("Brown & White Snakeskin", "棕白蛇纹"),
            ("Brown Leather & Gold", "棕皮金扣"),
            ("Black Leather & Gold", "黑皮金扣"),
            ("Gold & Brown Leather", "金壳棕皮"),
            ("Gold & Chestnut Leather", "金壳栗皮"),
            ("Rose Gold & Turquoise Stone", "玫瑰金绿松石"),
            ("Rose Gold & Blue", "玫瑰金蓝盘"),
            ("White Gold & Green", "白金绿盘"),
            ("Yellow Gold & Opaline White", "黄金乳白盘"),
            ("Yellow Gold & Green", "黄金绿盘"),
            ("Platinum & Lacquered Blue", "铂金烤漆蓝"),
            ("Platinum & Lacquered Green", "铂金烤漆绿"),
            ("Platinum & Lacquered Red", "铂金烤漆红"),
            ("Platinum & Sapphire", "铂金蓝宝石"),
            ("Platinum & Diamond", "铂金钻款"),
            ("Platinum & Icy Blue", "铂金冰蓝"),
            ("Gold & Diamond", "金壳钻款"),
            ("Gold & Sapphire", "金壳蓝宝石"),
            ("Gold & Green", "金壳绿盘"),
            ("Gold & Black", "金壳黑盘"),
            ("Gold & White", "金壳白盘"),
            ("Steel & Opaline Salmon", "精钢鲑粉盘"),
            ("Steel & Black", "精钢黑盘"),
            ("Navy & Gray", "藏青灰"),
            ("Black Patent Crocodile", "黑色漆皮鳄纹"),
            ("Anthracite Snakeskin", "煤灰蛇纹"),
            ("Pewter Pinstripe", "锡灰细条纹"),
            ("Taupe Pinstripe", "灰褐细条纹"),
            ("Black Pinstripe", "黑色细条纹"),
            ("Plum Jacquard", "梅紫提花"),
            ("Dark Blue Leather", "深蓝皮"),
            ("Chestnut Leather", "栗色皮"),
            ("White Leather", "白皮"),
            ("Black Leather", "黑皮"),
            ("Black Patent", "黑色漆皮"),
            ("Black Diamante", "黑色水钻"),
            ("Black Suede", "黑色麂皮"),
            ("Midnight Blue", "午夜蓝"),
            ("Navy Velvet", "海军蓝天鹅绒"),
            ("Oyster Satin", "牡蛎白缎面"),
            ("Champagne Satin", "香槟缎面"),
            ("Burgundy Satin", "酒红缎面"),
            ("Black Satin", "黑色缎面"),
            ("White Satin", "白色缎面"),
            ("Gold Chainlink", "金色链带"),
            ("Gunmetal Chainlink", "枪灰链带"),
            ("Platinum Chainlink", "铂金链带"),
            ("Dark Slate", "深板岩灰"),
            ("Baby Blue", "浅粉蓝"),
            ("Ruby Red", "宝石红"),
            ("Pale Gold", "淡金"),
            ("Champagne", "香槟色"),
            ("Oyster", "牡蛎白"),
            ("Camel", "驼色"),
            ("Ivory", "象牙白"),
            ("Olive", "橄榄绿"),
            ("Silver", "银色"),
            ("Gold", "金色"),
            ("Black", "黑色"),
            ("White", "白色"),
            ("Red", "红色"),
        ] {
            sp = sp.replace(en, zh);
        }
        return Some(format!("{item_zh} · {sp}"));
    }
    None
}

fn translate_clauses(s: &str) -> Option<String> {
    let mut out = s.to_owned();
    let mut changed = false;
    for (en, zh) in [
        ("We make house calls. In reverse.", "我们提供上门服务——反过来那种。"),
        ("Dress to kill.", "盛装以赴，致命一击。"),
        ("Available on request.", "按需供应。"),
        ("Hold Y", "按住 △"),
        ("Press Y", "按 △"),
        ("hold Y", "按住 △"),
        ("press Y", "按 △"),
    ] {
        if out.contains(en) {
            out = out.replace(en, zh);
            changed = true;
        }
    }
    changed.then_some(out)
}

fn lookup_any(s: &str) -> Option<&'static str> {
    if let Some(v) = exact(s) { return Some(v); }
    if let Some(v) = extra_exact(s) { return Some(v); }
    None
}

fn lookup_ci(s: &str) -> Option<String> {
    if let Some(v) = lookup_any(s) { return Some(v.to_owned()); }
    let lower = s.to_ascii_lowercase();
    if let Some(v) = lookup_any(&lower) { return Some(v.to_owned()); }
    let mut chars = s.chars();
    if let Some(first) = chars.next() {
        let cap = first.to_uppercase().to_string() + chars.as_str();
        if let Some(v) = lookup_any(&cap) { return Some(v.to_owned()); }
    }
    None
}

fn translate_dynamic(s: &str) -> Option<String> {
    let t = s.trim();
    let pre = &s[..s.len() - s.trim_start().len()];
    let post = &s[s.trim_end().len()..];

    // Luxury apparel / watches
    if let Some(v) = translate_lux_name(t) {
        return Some(format!("{pre}{v}{post}"));
    }

    // Dealer / wardrobe / home HUD bars with PS5 symbols
    if let Some(rest) = t.strip_suffix("    Left/Right    A  Browse    B  Leave") {
        return Some(format!("{pre}{rest}    方向左/右    × 浏览    ○ 离开{post}"));
    }
    if let Some(rest) = t.strip_suffix("    A  Review    B  Back") {
        return Some(format!("{pre}{rest}    × 查看    ○ 返回{post}"));
    }
    if t.contains("    A  Buy for ") && t.ends_with("    B  Cancel") {
        let v = t.replace("    A  Buy for ", "    × 购买 ").replace("    B  Cancel", "    ○ 取消");
        return Some(format!("{pre}{v}{post}"));
    }
    if t.contains("   Left/Right  Change   A  Sleep   B  Back") {
        let v = t.replace("Sleep until ", "睡到 ").replace("   Left/Right  Change   A  Sleep   B  Back", "   方向左/右 调整   × 睡觉   ○ 返回");
        return Some(format!("{pre}{v}{post}"));
    }
    if t.contains("   Left/Right  Browse   A  Wear   B  Back") {
        let v = t.replace(" (worn)", "（当前穿着）").replace("   Left/Right  Browse   A  Wear   B  Back", "   方向左/右 浏览   × 穿上   ○ 返回");
        return Some(format!("{pre}{v}{post}"));
    }
    if t.starts_with("Pandakea   |   ") {
        let rest = t.trim_start_matches("Pandakea   |   ");
        if let Some((dept, count)) = rest.split_once("   ") {
            let dz = lookup_ci(dept).unwrap_or_else(|| dept.to_owned());
            return Some(format!("{pre}Pandakea  |  {dz}  {count}{post}"));
        }
    }
    if t.ends_with("  Y  My furniture  B  Back") {
        let head = t.trim_end_matches("  Y  My furniture  B  Back").trim();
        let hz = if head.is_empty() { String::new() } else { translate(head).into_owned() + "  " };
        return Some(format!("{pre}{hz}△ 我的家具  ○ 返回{post}"));
    }
    if t.starts_with("Item   ") && t.contains(" / ") {
        return Some(format!("{pre}商品  {}{post}", t.trim_start_matches("Item   ")));
    }
    if t.starts_with("Free slots   ") && t.contains("New piece uses ") {
        let v = t.replace("Free slots   ", "剩余格数  ").replace("   |   New piece uses ", "  |  本件占用 ");
        return Some(format!("{pre}{v}{post}"));
    }
    if t.contains(" free  |  New piece needs ") {
        let v = t.replace(" free  |  New piece needs ", " 格空位 | 需占用 ").replace(". Store furniture first.", " 格，请先收起家具。");
        return Some(format!("{pre}{v}{post}"));
    }
    if t.starts_with("Space used   ") {
        return Some(format!("{pre}已用空间  {}{post}", t.trim_start_matches("Space used   ")));
    }

    // Chinese prefix post-translation (e.g. "买下Pastry counter", "雇用Doorman")
    for (pfx, zh_pfx) in [
        ("买下", "买下"),
        ("雇用", "雇佣 "),
        ("购买 ", "购买 "),
        ("雇佣 ", "雇佣 "),
    ] {
        if let Some(rest) = t.strip_prefix(pfx) {
            if rest.bytes().any(|b| b.is_ascii_alphabetic()) {
                let (item, price) = rest.find(" $").map(|i| rest.split_at(i)).unwrap_or((rest, ""));
                if let Some(zh) = lookup_ci(item.trim()) {
                    return Some(format!("{pre}{zh_pfx}{zh}{price}{post}"));
                }
            }
        }
    }

    // Dynamic "Hold Y   ..." prompts
    if let Some(rest) = t.strip_prefix("Hold Y   ") {
        if let Some(place) = rest.strip_prefix("Enter ") {
            let zh = lookup_ci(place).unwrap_or_else(|| place.to_owned());
            return Some(format!("{pre}按住 △   进入{zh}{post}"));
        }
        if let Some(place) = rest.strip_prefix("Leave ") {
            let zh = lookup_ci(place).unwrap_or_else(|| place.to_owned());
            return Some(format!("{pre}按住 △   离开{zh}{post}"));
        }
        if let Some(amt) = rest.strip_prefix("Stash ") {
            return Some(format!("{pre}按住 △   存入 {amt}{post}"));
        }
        if let Some(amt) = rest.strip_prefix("Take ") {
            return Some(format!("{pre}按住 △   取出 {amt}{post}"));
        }
        if let Some(inner) = rest.strip_prefix("Collect ").and_then(|u| u.strip_suffix(" from the vault")) {
            return Some(format!("{pre}按住 △   从金库收取 {inner}{post}"));
        }
        if let Some(inner) = rest.strip_prefix("Collect ") {
            if let Some((amt, from)) = inner.split_once(" from ") {
                let fz = lookup_ci(from).unwrap_or_else(|| from.to_owned());
                return Some(format!("{pre}按住 △   从{fz}收取 {amt}{post}"));
            }
            return Some(format!("{pre}按住 △   收取 {inner}{post}"));
        }
        if let Some(dest) = rest.strip_prefix("Lift to the ") {
            let dz = lookup_ci(dest).unwrap_or_else(|| dest.to_owned());
            return Some(format!("{pre}按住 △   乘电梯前往{dz}{post}"));
        }
        if let Some(bag) = rest.strip_prefix("Take a Stash Bag for the ") {
            let bz = lookup_ci(bag).unwrap_or_else(|| bag.to_owned());
            return Some(format!("{pre}按住 △   领取藏匿包以装运{bz}{post}"));
        }
        if rest.starts_with("Sell your load") {
            let v = rest.replace("Sell your load here for ", "在此出售货物得 ").replace("Sell your load for ", "出售货物得 ");
            return Some(format!("{pre}按住 △   {v}{post}"));
        }
        if rest.starts_with("Sell ") {
            let v = rest.replace(" here for ", " 在此售得 ").replace(" for ", " 售得 ").replace("a buyer pays up to ", "买家最高出价 ");
            return Some(format!("{pre}按住 △   出售{v}{post}"));
        }
        if rest.starts_with("Load ") {
            let v = rest.replace(" (up to ", "（买家最高 ").replace(" at a buyer)", "）");
            return Some(format!("{pre}按住 △   装货 {v}{post}"));
        }
        let rz = lookup_ci(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("{pre}按住 △   {rz}{post}"));
    }

    // Dynamic sentences for upgrades / businesses / partnerships
    if let Some(inner) = t.strip_prefix("The ").and_then(|u| u.strip_suffix(" partnership")) {
        let iz = lookup_ci(inner).unwrap_or_else(|| inner.to_owned());
        return Some(format!("{pre}{iz}合伙生意{post}"));
    }
    if let Some(rest) = t.strip_prefix("Upgrades for ").and_then(|u| u.strip_suffix(". What you buy works at once and stays with it.")) {
        let rz = lookup_ci(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("{pre}{rz}的升级项。购买后立即生效并永久保留。{post}"));
    }
    if let Some(rest) = t.strip_prefix("Your takings wait up to ").and_then(|u| u.strip_suffix('.')) {
        if let Some((a, b)) = rest.split_once(" instead of ") {
            return Some(format!("{pre}收益最长可保留 {a}（原为 {b}）。{post}"));
        }
    }
    if let Some(amt) = t.strip_prefix("Takings rise to ").and_then(|u| u.strip_suffix(" a day.")) {
        return Some(format!("{pre}每日收益提升至 {amt}。{post}"));
    }
    if let Some(rest) = t.strip_prefix("Supplies cost ").and_then(|u| u.strip_suffix('.')) {
        if let Some((a, b)) = rest.split_once(" each, not ") {
            return Some(format!("{pre}原料单价降至 {a}（原为 {b}）。{post}"));
        }
        if let Some(a) = rest.strip_suffix(" each") {
            return Some(format!("{pre}原料单价 {a}。{post}"));
        }
    }
    if let Some(rest) = t.strip_prefix("Buyers pay ").and_then(|u| u.strip_suffix(" before the distance bonus.")) {
        return Some(format!("{pre}买家收购价（不含距离加成）：{rest}。{post}"));
    }
    if let Some(rest) = t.strip_prefix("With its upgrades it earns ") {
        if let Some((a, b)) = rest.split_once(" a day. Takings wait up to ") {
            return Some(format!("{pre}升级后每日收益 {a}，收益最长保留 {}。{post}", b.trim_end_matches('.')));
        }
    }
    if let Some(rest) = t.strip_prefix("Earn ") {
        if let Some((a, b)) = rest.split_once(" per full game day, paid into BuckMe. We hold up to ") {
            let cap = b.trim_end_matches(" of dividends.");
            return Some(format!("{pre}每满一个游戏日赚取 {a}，自动打入 BuckMe；最多暂存 {cap} 分红。{post}"));
        }
    }
    if let Some(rest) = t.strip_prefix("The whole company, including the department that handles complaints. ") {
        let tz = translate(rest);
        return Some(format!("{pre}收购整家公司（含投诉处理部门）。{tz}{post}"));
    }
    if let Some(amt) = t.strip_prefix("Accrued dividends: ").and_then(|u| u.strip_suffix('.')) {
        return Some(format!("{pre}累计分红：{amt}。{post}"));
    }
    if let Some(pct) = t.strip_prefix("Processing: ") {
        return Some(format!("{pre}处理中：{pct}{post}"));
    }
    if let Some(rest) = t.strip_suffix(" is private. Other customers stay out while you are inside.") {
        let rz = lookup_ci(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("{pre}{rz}已设为私密。你在店内时其他顾客不会入内。{post}"));
    }
    if let Some(rest) = t.strip_suffix(" is open to everyone again.") {
        let rz = lookup_ci(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("{pre}{rz}已恢复对外开放。{post}"));
    }

    // Drugs / Empire summary & states
    if let Some(rest) = t.strip_prefix("Operations owned: ").and_then(|u| u.strip_suffix('.')) {
        return Some(format!("{pre}已拥有产业：{rest}。{post}"));
    }
    if let Some(rest) = t.strip_prefix("Stock value: ").and_then(|u| u.strip_suffix('.')) {
        return Some(format!("{pre}库存估值：{rest}。{post}"));
    }
    if let Some(rest) = t.strip_prefix("Your load: ").and_then(|u| u.strip_suffix('.')) {
        let rz = if rest == "nothing" { "无".to_owned() } else { translate(rest).into_owned() };
        return Some(format!("{pre}随身货物：{rz}。{post}"));
    }
    if let Some(rest) = t.strip_prefix("Owed to you: ").and_then(|u| u.strip_suffix('.')) {
        return Some(format!("{pre}待结欠款：{rest}。{post}"));
    }
    if let Some(rest) = t.strip_prefix("Earned so far: ").and_then(|u| u.strip_suffix('.')) {
        return Some(format!("{pre}累计收益：{rest}。{post}"));
    }
    if let Some(rest) = t.strip_prefix("Makes ").and_then(|u| u.strip_suffix(" per in-game hour while supplies last.")) {
        return Some(format!("{pre}原料充足时每游戏小时产出 {rest}。{post}"));
    }
    if let Some(rest) = t.strip_prefix("Load ").and_then(|u| u.strip_suffix(" here. Buyers pay more for longer deliveries.")) {
        return Some(format!("{pre}在此装载{rest}。送货距离越远，买家出价越高。{post}"));
    }

    // Hangar / Pets / Island / Cruise
    if let Some(n) = t.strip_prefix("Aircraft in hangar: ").and_then(|u| u.strip_suffix('.')) {
        return Some(format!("{pre}机库内飞行器：{n} 架。{post}"));
    }
    if let Some(rest) = t.strip_prefix("Shares ").and_then(|u| u.strip_suffix('.')) {
        let rz = lookup_ci(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("{pre}共用{rz}。{post}"));
    }
    if let Some(rest) = t.strip_prefix("Stock sold. Couriers are taking ").and_then(|u| u.strip_suffix(" to your vault.")) {
        return Some(format!("{pre}货物已售出，信使正在将 {rest} 送往金库。{post}"));
    }
    if let Some(rest) = t.strip_prefix("In transit    ") {
        return Some(format!("{pre}运送中    {}{post}", rest.replace(" in ", "，共 ").replace(" bags", " 袋").replace(" bag", " 袋")));
    }
    if let Some(rest) = t.strip_prefix("Sail to the ") {
        let rz = lookup_ci(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("{pre}驶向{rz}{post}"));
    }
    if let Some(rest) = t.strip_prefix("Sail to ") {
        let rz = lookup_ci(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("{pre}驶向{rz}{post}"));
    }
    if let Some(rest) = t.strip_prefix("Sail south of ") {
        let rz = lookup_ci(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("{pre}驶至{rz}以南{post}"));
    }
    if let Some(rest) = t.strip_prefix("Sail east of ") {
        let rz = lookup_ci(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("{pre}驶至{rz}以东{post}"));
    }
    if let Some(rest) = t.strip_prefix("Sail north of ") {
        let rz = lookup_ci(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("{pre}驶至{rz}以北{post}"));
    }
    if let Some(rest) = t.strip_prefix("Sail west of ") {
        let rz = lookup_ci(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("{pre}驶至{rz}以西{post}"));
    }
    if let Some(rest) = t.strip_prefix("Sail to: ") {
        let rz = lookup_ci(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("{pre}驶向：{rz}{post}"));
    }
    if let Some(rest) = t.strip_prefix("Go to ") {
        let rz = lookup_ci(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("{pre}前往{rz}{post}"));
    }
    if let Some(rest) = t.strip_prefix("Skipping to the arrival: ").and_then(|u| u.strip_suffix('.')) {
        let rz = lookup_ci(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("{pre}已跳过航程，抵达：{rz}。{post}"));
    }
    if let Some(rest) = t.strip_prefix("The captain sets course for ").and_then(|u| u.strip_suffix('.')) {
        let rz = lookup_ci(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("{pre}船长已设定航向：{rz}。{post}"));
    }
    if let Some(rest) = t.strip_prefix("Entering ").and_then(|u| u.strip_suffix('.')) {
        let rz = lookup_ci(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("{pre}正在进入{rz}。{post}"));
    }
    if let Some(rest) = t.strip_prefix("Leaving ").and_then(|u| u.strip_suffix('.')) {
        let rz = lookup_ci(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("{pre}正在离开{rz}。{post}"));
    }
    if let Some(rest) = t.strip_prefix("View ") {
        let rz = lookup_ci(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("{pre}查看{rz}{post}"));
    }
    if let Some(rest) = t.strip_prefix("Garage: ") {
        let rz = lookup_ci(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("{pre}车库：{rz}{post}"));
    }
    if let Some(rest) = t.strip_prefix("Vehicle ") {
        return Some(format!("{pre}载具 {}{post}", rest.replace(" of ", " / ")));
    }
    if let Some(rest) = t.strip_prefix("Meet the dealer at the cab.   ") {
        return Some(format!("{pre}前往货车驾驶室找商人。   {rest}{post}"));
    }
    if let Some(rest) = t.strip_prefix("Call valet: ") {
        return Some(format!("{pre}呼叫代客泊车：{rest}{post}"));
    }

    // Recovery address & Add 50 bays for $price
    if let Some(rest) = t.strip_prefix("Recovery address: ") {
        let zh = lookup_ci(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("{pre}救援送达地址：{zh}{post}"));
    }
    if let Some(price) = t.strip_prefix("Add 50 bays for ") {
        return Some(format!("{pre}花 {price} 扩建 50 个车位{post}"));
    }
    if let Some(rest) = t.strip_prefix("Bay ") {
        if rest.chars().all(|c| c.is_ascii_digit()) && !rest.is_empty() {
            return Some(format!("{pre}{rest} 号车位{post}"));
        }
        if let Some((num, tail)) = rest.split_once(" · ") {
            return Some(format!("{pre}{num} 号车位 · {tail}{post}"));
        }
        if let Some((num, serial)) = rest.split_once(": Serial ") {
            return Some(format!("{pre}{num} 号车位：编号 {serial}{post}"));
        }
        if let Some(num) = rest.strip_suffix(" unmarked.") {
            return Some(format!("{pre}已取消 {num} 号车位标记。{post}"));
        }
        if let Some(num) = rest.strip_suffix(" marked at Vice Dock.") {
            return Some(format!("{pre}已在罪恶港标记 {num} 号车位。{post}"));
        }
        if let Some(num) = rest.strip_suffix(". Get in to take the vehicle out.") {
            return Some(format!("{pre}{num} 号车位。上车即可驶出。{post}"));
        }
    }
    if let Some(n) = t.strip_suffix(" found") {
        if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) {
            return Some(format!("{pre}找到 {n} 辆{post}"));
        }
    }
    if let Some(rest) = t.strip_prefix("Vice Dock · ").and_then(|u| u.strip_suffix(" bays used")) {
        if let Some((a, b)) = rest.split_once(" of ") {
            return Some(format!("{pre}罪恶港 · 已用 {a}/{b} 个车位{post}"));
        }
    }
    if let Some(rest) = t.strip_suffix(" bays used.") {
        if let Some((a, b)) = rest.split_once(" of ") {
            return Some(format!("{pre}已用 {a}/{b} 个车位。{post}"));
        }
    }
    if let Some(n) = t.strip_prefix("Free slots ") {
        return Some(format!("{pre}剩余格数 {n}{post}"));
    }
    if let Some(rest) = t.strip_prefix("‹  ") {
        let zh = crate::lookup(rest).unwrap_or_else(|| translate(rest).into_owned());
        if zh != rest {
            return Some(format!("{pre}‹  {zh}{post}"));
        }
    }
    if let Some(rest) = t.strip_prefix("< ") {
        let zh = crate::lookup(rest).unwrap_or_else(|| translate(rest).into_owned());
        if zh != rest {
            return Some(format!("{pre}< {zh}{post}"));
        }
    }
    if let Some(num) = t.strip_prefix("ART. ") {
        return Some(format!("{pre}货号 {num}{post}"));
    }
    if let Some(n) = t.strip_prefix("Garage spots: ").and_then(|u| u.strip_suffix('.')) {
        return Some(format!("{pre}车库车位数：{n}。{post}"));
    }
    if let Some(n) = t.strip_prefix("Vehicles parked: ").and_then(|u| u.strip_suffix('.')) {
        return Some(format!("{pre}已停放车辆：{n}。{post}"));
    }
    if let Some(n) = t.strip_prefix("You own ").and_then(|u| u.strip_suffix(" of these.")) {
        return Some(format!("{pre}你已拥有 {n} 辆此车型。{post}"));
    }
    if let Some(rest) = t.strip_prefix("Walk-in vault    ") {
        return Some(format!("{pre}步入式金库    {rest}{post}"));
    }
    if let Some(n) = t.strip_prefix("Owned x") {
        if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) {
            return Some(format!("{pre}已拥有 ×{n}{post}"));
        }
    }
    if let Some(amt) = t.strip_suffix(" a day, at midnight") {
        return Some(format!("{pre}每日 {amt}（午夜）{post}"));
    }
    if let Some(amt) = t.strip_suffix(" a day") {
        return Some(format!("{pre}每日 {amt}{post}"));
    }
    if let Some(rest) = t.strip_prefix("Collect ") {
        return Some(format!("{pre}收取 {rest}{post}"));
    }
    if let Some(rest) = t.strip_prefix("Hire ") {
        let (who, price) = rest.find(" $").map(|i| rest.split_at(i)).unwrap_or((rest, ""));
        if let Some(zh) = lookup_ci(who) {
            return Some(format!("{pre}雇佣 {zh}{price}{post}"));
        }
    }
    if let Some(rest) = t.strip_prefix("Buy ") {
        if let Some(need) = rest.strip_suffix(" first.") {
            let nz = lookup_ci(need).unwrap_or_else(|| need.to_owned());
            return Some(format!("{pre}请先购买{nz}。{post}"));
        }
        if let Some(need) = rest.strip_suffix(" first") {
            let nz = lookup_ci(need).unwrap_or_else(|| need.to_owned());
            return Some(format!("{pre}请先购买{nz}{post}"));
        }
        let (who, price) = rest.find(" $").map(|i| rest.split_at(i)).unwrap_or((rest, ""));
        if let Some(zh) = lookup_ci(who) {
            return Some(format!("{pre}购买 {zh}{price}{post}"));
        }
    }
    if let Some(rest) = t.strip_prefix("Add ") {
        let (who, price) = rest.find(" $").map(|i| rest.split_at(i)).unwrap_or((rest, ""));
        if let Some(zh) = lookup_ci(who) {
            return Some(format!("{pre}添加 {zh}{price}{post}"));
        }
    }
    for (suffix, zh_prefix) in [
        (" installed", "已安装 "),
        (" hired", "已雇佣 "),
        (" in place", "已到位 "),
    ] {
        if let Some(core) = t.strip_suffix(suffix) {
            if let Some((a, b)) = core.split_once(" of ") {
                if a.chars().all(|c| c.is_ascii_digit()) && b.chars().all(|c| c.is_ascii_digit()) {
                    return Some(format!("{pre}{zh_prefix}{a}/{b}{post}"));
                }
            }
        }
    }
    if let Some((a, b)) = t.split_once(" of ") {
        if !a.is_empty() && !b.is_empty() && a.chars().all(|c| c.is_ascii_digit()) && b.chars().all(|c| c.is_ascii_digit()) {
            return Some(format!("{pre}{a} / {b}{post}"));
        }
    }
    if let Some(rest) = t.strip_prefix("Home: make ").and_then(|u| u.strip_suffix(" your main home")) {
        let zh = lookup_ci(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("{pre}住宅：将 {zh} 设为主住宅{post}"));
    }
    if let Some(dest) = t.strip_prefix("Cruise ship: sail to ") {
        let zh = lookup_ci(dest).unwrap_or_else(|| dest.to_owned());
        return Some(format!("{pre}邮轮：驶向 {zh}{post}"));
    }
    if let Some(rest) = t.strip_prefix("Cruise ship: ") {
        let (pack, price) = rest.find(" $").map(|i| rest.split_at(i)).unwrap_or((rest, ""));
        if let Some(zh) = lookup_ci(pack) {
            return Some(format!("{pre}邮轮：{zh}{price}{post}"));
        }
    }
    if t.starts_with("Hire a crew for your ") && t.ends_with("stay hired.") {
        return Some("为你的游艇雇佣船员。只要你靠近游艇他们就会在船上值守，并长期留任。".to_owned());
    }
    if t.starts_with("Furniture for the decks of your ") && t.ends_with("near the yacht.") {
        return Some("为你的游艇购置甲板家具，只要你靠近游艇就会自动摆放就位。".to_owned());
    }
    if t.starts_with("Your stash of cash is kept in your main home.") {
        return Some("你的现金储备存放在主住宅中。在储物点长按 △ 即可存取现金。".to_owned());
    }
    if t.starts_with("Your wanted level is withdrawn, and the police leave you alone for ") {
        return Some("消除当前通缉星级，并在一段时间内让警方不再追捕你。一星起价，每增加一星额外加收费用。".to_owned());
    }
    if t.starts_with("For ") && t.contains("the police are otherwise engaged: they ignore you and you cannot become wanted.") {
        return Some("在生效期间警方将对你睁只眼闭只眼，不会触发任何通缉星级。通缉状态下不可使用。".to_owned());
    }
    if t.starts_with("Traffic is kept off the road to your map marker, and the police ignore you until you arrive.") {
        return Some("清空前往地图导航点沿线的车流，且抵达前警方不会理会你。费用按基础费加距离计价（有上限）。".to_owned());
    }
    if t.starts_with("A 300 m cruise ship with a captain.") {
        return Some("一艘 300 米长的配备船长邮轮。在本页选择目的地即可由船长自动航行，也可在舵台亲自驾驶。距舵台几步远按住 △ 可前往下层：客舱、4 层甲板、阳光甲板、泳池甲板与停机坪。邮轮停泊在费舍尔岛以南开阔海域。".to_owned());
    }
    if let Some(rest) = t.strip_prefix("It parks in a free spot in one of your garages") {
        let _ = rest;
        return Some("购买后停入你名下车库的空位，并立即出现在“我的载具”中。".to_owned());
    }
    if let Some(rest) = t.strip_suffix(" is now yours.") {
        let rz = lookup_ci(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("{pre}{rz}已归你所有。{post}"));
    }
    if let Some(rest) = t.strip_suffix(" not bought.") {
        let rz = lookup_ci(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("{pre}{rz}未购买成功。{post}"));
    }
    // Money shortfall (shopmoney.rs)
    if let Some(amt) = t.strip_prefix("Not enough money. You are ").and_then(|u| u.strip_suffix(" short.")) {
        return Some(format!("{pre}余额不足，还差 {amt}。{post}"));
    }
    if let Some(amt) = t.strip_prefix("You are ").and_then(|u| u.strip_suffix(" short.")) {
        return Some(format!("{pre}还差 {amt}。{post}"));
    }
    // Distance HUD prompts (shoprides.rs, shopair.rs, shopstash.rs, shopdealertruck.rs, shopwater.rs, shoplot.rs, shopcruise.rs)
    if let Some(d) = t.strip_prefix("Your chauffeur is waiting.   ").and_then(|u| u.strip_suffix(" m")) {
        return Some(format!("{pre}专车司机正在等候   {d} 米{post}"));
    }
    if let Some(d) = t.strip_prefix("PandaMed   Exit your vehicle to board.   ").and_then(|u| u.strip_suffix(" m")) {
        return Some(format!("{pre}PandaMed 请下车登车   {d} 米{post}"));
    }
    if let Some(d) = t.strip_prefix("PandaMed   Meet the armored truck outside.   ").and_then(|u| u.strip_suffix(" m")) {
        return Some(format!("{pre}PandaMed 请到室外登装甲车   {d} 米{post}"));
    }
    if let Some(d) = t.strip_prefix("Meet the dealer at the cab.   ").and_then(|u| u.strip_suffix(" m")) {
        return Some(format!("{pre}前往货车驾驶室找商人   {d} 米{post}"));
    }
    if let Some(rest) = t.strip_suffix(" m") {
        if let Some((label, dist)) = rest.rsplit_once("   ") {
            if !dist.is_empty() && dist.chars().all(|c| c.is_ascii_digit() || c == '.') {
                let lz = lookup_any(label)
                    .map(str::to_owned)
                    .or_else(|| lookup_ci(label))
                    .unwrap_or_else(|| label.to_owned());
                if lz != label || label.starts_with("PandaMed") {
                    return Some(format!("{pre}{lz}   {dist} 米{post}"));
                }
            }
        }
        if let Some(rest2) = rest.strip_prefix("Helicopter landing · ") {
            if let Some((dir, dist)) = rest2.rsplit_once(" · ") {
                return Some(format!("{pre}直升机降落点 · {} · {dist} 米{post}", compass_zh(dir)));
            }
        }
        if let Some(rest2) = rest.strip_prefix("Helicopter · ") {
            if let Some((dir, dist)) = rest2.rsplit_once(" · ") {
                return Some(format!("{pre}直升机 · {} · {dist} 米{post}", compass_zh(dir)));
            }
        }
        if let Some((dest, dist)) = rest.rsplit_once(" · ") {
            if !dist.is_empty() && dist.chars().all(|c| c.is_ascii_digit() || c == '.') {
                if let Some(num) = dest.strip_prefix("Bay ") {
                    return Some(format!("{pre}{num} 号车位 · {dist} 米{post}"));
                }
                let dz = lookup_ci(dest).unwrap_or_else(|| dest.to_owned());
                return Some(format!("{pre}{dz} · {dist} 米{post}"));
            }
        }
    }
    if let Some(n) = t.strip_prefix("Step ").and_then(|u| u.strip_suffix(" m away from the helipad centre")) {
        return Some(format!("{pre}请远离停机坪中心 {n} 米{post}"));
    }
    if let Some(n) = t.strip_prefix("Looking for a pickup spot within ").and_then(|u| u.strip_suffix(" m")) {
        return Some(format!("{pre}正在 {n} 米内寻找接机点{post}"));
    }
    if let Some(n) = t.strip_prefix("Looking for a landing spot within ").and_then(|u| u.strip_suffix(" m")) {
        return Some(format!("{pre}正在 {n} 米内寻找降落点{post}"));
    }
    if let Some(rest) = t.strip_prefix("Landing ").and_then(|u| u.strip_suffix('.')) {
        if let Some((n, place)) = rest.split_once(" m from ") {
            let pz = lookup_ci(place).unwrap_or_else(|| place.to_owned());
            return Some(format!("{pre}将在距{pz} {n} 米处降落。{post}"));
        }
    }
    if let Some(rest) = t.strip_prefix("Boat pickup at ").and_then(|u| u.strip_suffix(" m away.")) {
        if let Some((loc, n)) = rest.rsplit_once(", ") {
            let lz = lookup_ci(loc).unwrap_or_else(|| loc.to_owned());
            return Some(format!("{pre}船只停靠在{lz}，距离 {n} 米。{post}"));
        }
    }
    if let Some(n) = t.strip_prefix("Cash stash nearby (").and_then(|u| u.strip_suffix(" m)")) {
        return Some(format!("{pre}附近有现金储藏点（{n} 米）{post}"));
    }
    if let Some(n) = t.strip_prefix("The captain will stop offshore, ").and_then(|u| u.strip_suffix(" m from your waypoint.")) {
        return Some(format!("{pre}船长将在离岸处停船，距导航点 {n} 米。{post}"));
    }
    if let Some(n) = t.strip_prefix("Your marker is too close. Set it at least ").and_then(|u| u.strip_suffix(" m away.")) {
        return Some(format!("{pre}导航点距离过近，请设置在至少 {n} 米外。{post}"));
    }
    // Chooser / Wardrobe / Sleep / Arms dealer HUD bars (PS5 symbols)
    if let Some(head) = t.strip_suffix("   Left/Right  Browse   A  Wear   B  Back") {
        let hz = head.replace(" (worn)", "（已穿戴）");
        return Some(format!("{pre}{hz}   ←/→ 浏览   × 穿上   ○ 返回{post}"));
    }
    if let Some(head) = t.strip_suffix("   Left/Right  Change   A  Sleep   B  Back") {
        let hz = head.replace("   Sleep until ", "   睡到 ");
        return Some(format!("{pre}{hz}   ←/→ 调整   × 睡觉   ○ 返回{post}"));
    }
    if let Some(head) = t.strip_suffix("    Left/Right    A  Browse    B  Leave") {
        return Some(format!("{pre}{head}    ←/→ 切换    × 浏览    ○ 离开{post}"));
    }
    if let Some(head) = t.strip_suffix("    A  Review    B  Back") {
        return Some(format!("{pre}{head}    × 查看    ○ 返回{post}"));
    }
    if let Some(head) = t.strip_suffix("    B  Cancel") {
        if let Some((item, price)) = head.rsplit_once("    A  Buy for ") {
            return Some(format!("{pre}{item}    × 购买 {price}    ○ 取消{post}"));
        }
    }
    if let Some(why) = t.strip_prefix("Order declined. ") {
        let wz = translate_single(why).unwrap_or_else(|| why.to_owned());
        return Some(format!("{pre}订单被拒绝。{wz}{post}"));
    }
    if let Some(item) = t.strip_prefix("Purchased    ") {
        return Some(format!("{pre}已购买    {item}{post}"));
    }
    // Hold Y prompts
    if let Some(rest) = t.strip_prefix("Hold Y   ") {
        if let Some(place) = rest.strip_prefix("Enter ") {
            let pz = lookup_ci(place).unwrap_or_else(|| place.to_owned());
            return Some(format!("{pre}按住 △   进入{pz}{post}"));
        }
        if let Some(place) = rest.strip_prefix("Leave ") {
            let pz = lookup_ci(place).unwrap_or_else(|| place.to_owned());
            return Some(format!("{pre}按住 △   离开{pz}{post}"));
        }
        if let Some(c) = rest.strip_prefix("Collect ") {
            if let Some((amt, biz)) = c.split_once(" from ") {
                let bz = lookup_ci(biz).unwrap_or_else(|| biz.to_owned());
                return Some(format!("{pre}按住 △   从{bz}收取 {amt}{post}"));
            }
        }
        if let Some(amt) = rest.strip_prefix("Stash ") {
            return Some(format!("{pre}按住 △   存入 {amt}{post}"));
        }
        if let Some(amt) = rest.strip_prefix("Take ") {
            return Some(format!("{pre}按住 △   取出 {amt}{post}"));
        }
        if let Some(deck) = rest.strip_prefix("Lift to the ") {
            let dz = lookup_ci(deck).unwrap_or_else(|| deck.to_owned());
            return Some(format!("{pre}按住 △   乘电梯前往{dz}{post}"));
        }
        let rz = translate_single(rest).unwrap_or_else(|| rest.to_owned());
        return Some(format!("{pre}按住 △   {rz}{post}"));
    }
    // Guards / Bribes / Staff / Businesses / Home / Lot / Stash notices
    if let Some(amt) = t.strip_prefix("Paid ").and_then(|u| u.strip_suffix(". Your wanted level is cleared.")) {
        return Some(format!("{pre}已支付 {amt}，你的通缉等级已清除。{post}"));
    }
    if let Some(amt) = t.strip_prefix("Paid ").and_then(|u| u.strip_suffix(" in bodyguard wages.")) {
        return Some(format!("{pre}已支付保镖日薪 {amt}。{post}"));
    }
    if let Some(rest) = t.strip_prefix("The police will look away for ").and_then(|u| u.strip_suffix('.')) {
        let mins = rest.trim_end_matches(" minutes").trim_end_matches(" minute");
        return Some(format!("{pre}警方将在 {mins} 分钟内对你视而不见。{post}"));
    }
    if let Some(rest) = t.strip_prefix("Your ").and_then(|u| u.strip_suffix(" wage.")) {
        if let Some((who, amt)) = rest.split_once(" left. You could not pay the ") {
            let wz = lookup_ci(who).unwrap_or_else(|| who.to_owned());
            return Some(format!("{pre}你的{wz}已离职（无法支付 {amt} 日薪）。{post}"));
        }
    }
    if let Some(who) = t.strip_prefix("Your ").and_then(|u| u.strip_suffix(" was killed. Hire a new one in PandaMart.")) {
        let wz = lookup_ci(who).unwrap_or_else(|| who.to_owned());
        return Some(format!("{pre}你的{wz}已阵亡，可在 PandaMart 重新雇佣。{post}"));
    }
    if let Some(amt) = t.strip_suffix(" to collect from your businesses.") {
        return Some(format!("{pre}你的产业有 {amt} 待收取。{post}"));
    }
    if let Some(rest) = t.strip_prefix("Collected ") {
        if let Some((amt, biz)) = rest.split_once(" from ") {
            let bz = lookup_ci(biz.trim_end_matches('.')).unwrap_or_else(|| biz.to_owned());
            return Some(format!("{pre}已从{bz}收取 {amt}{post}"));
        }
    }
    if let Some(rest) = t.strip_prefix("You slept until ").and_then(|u| u.strip_suffix('.')) {
        return Some(format!("{pre}你睡到了 {rest}。{post}"));
    }
    if let Some(rest) = t.strip_prefix("You slept ").and_then(|u| u.strip_suffix('.')) {
        return Some(format!("{pre}你睡了 {rest}。{post}"));
    }
    if let Some(rest) = t.strip_prefix("You worked out for ").and_then(|u| u.strip_suffix('.')) {
        return Some(format!("{pre}你锻炼了 {rest}。{post}"));
    }
    if let Some(deck) = t.strip_prefix("You are on the ").and_then(|u| u.strip_suffix('.')) {
        let dz = lookup_ci(deck).unwrap_or_else(|| deck.to_owned());
        return Some(format!("{pre}你当前位于{dz}。{post}"));
    }
    if let Some(n) = t.strip_prefix("Parked in bay ").and_then(|u| u.strip_suffix(". Get in it to take it out.")) {
        return Some(format!("{pre}已停入 {n} 号车位，上车即可驶出。{post}"));
    }
    if let Some(rest) = t.strip_prefix("Your parking lot is full (").and_then(|u| u.strip_suffix(").")) {
        if let Some((a, b)) = rest.split_once(" of ") {
            return Some(format!("{pre}你的停车场已满（{a}/{b}）。{post}"));
        }
    }
    if let Some(rest) = t.strip_suffix('.').and_then(|u| u.split_once(" stashed. Stash: ")) {
        return Some(format!("{pre}已存入 {}。储藏现金：{}。{post}", rest.0, rest.1));
    }
    if let Some(rest) = t.strip_suffix('.').and_then(|u| u.split_once(" taken; your accounts are full. Stash: ")) {
        return Some(format!("{pre}已取出 {}（账户已满）。储藏现金：{}。{post}", rest.0, rest.1));
    }
    if let Some(rest) = t.strip_suffix('.').and_then(|u| u.split_once(" taken. Stash: ")) {
        return Some(format!("{pre}已取出 {}。储藏现金：{}。{post}", rest.0, rest.1));
    }
    if let Some(why) = t.strip_prefix("Not stashed: ") {
        let wz = translate_single(why).unwrap_or_else(|| why.to_owned());
        return Some(format!("{pre}未能存入：{wz}{post}"));
    }
    if let Some(why) = t.strip_prefix("Nothing taken: ") {
        let wz = translate_single(why).unwrap_or_else(|| why.to_owned());
        return Some(format!("{pre}未能取出：{wz}{post}"));
    }
    None
}

fn compass_zh(dir: &str) -> &str {
    match dir {
        "N" => "北",
        "NE" => "东北",
        "E" => "东",
        "SE" => "东南",
        "S" => "南",
        "SW" => "西南",
        "W" => "西",
        "NW" => "西北",
        other => other,
    }
}

fn translate_single(s: &str) -> Option<String> {
    if !s.bytes().any(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    if let Some(v) = lookup_any(s) {
        return Some(v.to_owned());
    }
    if let Some(v) = translate_dynamic(s) {
        return Some(v);
    }
    if let Some(v) = crate::lookup(s) {
        return Some(v);
    }
    let t = s.trim();
    let (base, status) = [" (For sale)", " (Locked)", " (Owned)"]
        .iter()
        .zip(["（待售）", "（未解锁）", "（已拥有）"])
        .find_map(|(k, v)| t.strip_suffix(k).map(|u| (u, v)))
        .unwrap_or((t, ""));
    let (base, price) = base.find(" $").map(|i| base.split_at(i)).unwrap_or((base, ""));
    let pre = &s[..s.len() - s.trim_start().len()];
    let post = &s[s.trim_end().len()..];
    if let Some(v) = lookup_any(base) {
        return Some(format!("{pre}{v}{price}{status}{post}"));
    }
    if let Some((a, b)) = base.split_once(": ") {
        let x = lookup_any(a);
        let y = lookup_any(b);
        if x.is_some() || y.is_some() {
            return Some(format!(
                "{pre}{}：{}{price}{status}{post}",
                x.unwrap_or(a),
                y.unwrap_or(b)
            ));
        }
    }
    if let Some(v) = translate_clauses(s) {
        return Some(v);
    }
    None
}

pub fn translate(s: &str) -> Cow<'_, str> {
    if crate::current() != crate::Lang::ZhCn || !s.bytes().any(|c| c.is_ascii_alphabetic()) {
        return Cow::Borrowed(s);
    }
    if let Some(v) = lookup_any(s) {
        return Cow::Borrowed(v);
    }
    if let Some(v) = translate_single(s) {
        return Cow::Owned(v);
    }
    // Multi-line fallback
    if s.contains('\n') {
        let mut changed = false;
        let parts: Vec<String> = s
            .split('\n')
            .map(|line| match translate_single(line) {
                Some(v) => { changed = true; v }
                None => line.to_owned(),
            })
            .collect();
        if changed {
            return Cow::Owned(parts.join("\n"));
        }
    }
    // Multi-sentence fallback (handles shopvoice pitch + about + live.lines concatenation)
    if s.contains(". ") {
        let mut changed = false;
        let segs: Vec<&str> = s.split(". ").collect();
        let mut out = String::with_capacity(s.len());
        for (idx, seg) in segs.iter().enumerate() {
            let with_dot = if idx + 1 < segs.len() { format!("{seg}.") } else { (*seg).to_owned() };
            if let Some(v) = translate_single(&with_dot).or_else(|| translate_single(seg)) {
                out.push_str(&v);
                changed = true;
            } else {
                out.push_str(&with_dot);
            }
            if idx + 1 < segs.len() && !out.ends_with('。') {
                out.push(' ');
            }
        }
        if changed {
            return Cow::Owned(out);
        }
    }
    Cow::Borrowed(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screenshot_regressions_and_hud_prompts() {
        crate::set(crate::Lang::ZhCn);
        assert_eq!(translate("Garage spots"), "车库车位数");
        assert_eq!(translate("Vehicles parked"), "已停放车辆");
        assert_eq!(
            translate("The Vault not bought. Not enough money. You are $748,280 short."),
            "金库俱乐部未购买成功。余额不足。还差 $748,280。"
        );
        assert_eq!(translate("Chauffeur   33 m"), "专车司机   33 米");
        assert_eq!(translate("Destination   120 m"), "目的地   120 米");
        assert_eq!(
            translate("Your chauffeur is waiting.   12 m"),
            "专车司机正在等候   12 米"
        );
        assert_eq!(
            translate("PandaMed   Exit your vehicle to board.   18 m"),
            "PandaMed 请下车登车   18 米"
        );
        assert_eq!(
            translate("Helicopter · NE · 420 m"),
            "直升机 · 东北 · 420 米"
        );
        assert_eq!(
            translate("Helicopter landing · SW · 85 m"),
            "直升机降落点 · 西南 · 85 米"
        );
        assert_eq!(
            translate("Cash stash nearby (14 m)"),
            "附近有现金储藏点（14 米）"
        );
        assert_eq!(
            translate("Hold Y   Board the helicopter"),
            "按住 △   登上直升机"
        );
        assert_eq!(
            translate("1/5  Casual (worn)   Left/Right  Browse   A  Wear   B  Back"),
            "1/5  Casual（当前穿着）   方向左/右 浏览   × 穿上   ○ 返回"
        );
    }
}

-- Adminer 5.3.0 PostgreSQL 15.13 dump
DROP TABLE IF EXISTS "attribute_values";
DROP SEQUENCE IF EXISTS attribute_values_id_seq;
CREATE SEQUENCE attribute_values_id_seq INCREMENT 1 MINVALUE 1 MAXVALUE 2147483647 CACHE 1;

CREATE TABLE "public"."attribute_values" (
    "id" integer DEFAULT nextval('attribute_values_id_seq') NOT NULL,
    "attribute_id" integer,
    "value" character varying(100) NOT NULL,
    "sort_order" integer DEFAULT '0',
    "is_active" boolean DEFAULT true,
    "created_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    "updated_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    CONSTRAINT "attribute_values_pkey" PRIMARY KEY ("id")
)
WITH (oids = false);

CREATE UNIQUE INDEX attribute_values_attribute_id_value_key ON public.attribute_values USING btree (attribute_id, value);

TRUNCATE "attribute_values";
INSERT INTO "attribute_values" ("id", "attribute_id", "value", "sort_order", "is_active", "created_at", "updated_at") VALUES
(1,	1,	'红色',	1,	'1',	'2025-07-31 07:07:27.160638',	'2025-07-31 07:07:27.160638'),
(2,	1,	'蓝色',	2,	'1',	'2025-07-31 07:07:27.160638',	'2025-07-31 07:07:27.160638'),
(3,	2,	'标准版',	1,	'1',	'2025-07-31 07:07:27.160638',	'2025-07-31 07:07:27.160638'),
(4,	2,	'豪华版',	2,	'1',	'2025-07-31 07:07:27.160638',	'2025-07-31 07:07:27.160638'),
(5,	3,	'2023',	1,	'1',	'2025-07-31 07:07:27.160638',	'2025-07-31 07:07:27.160638'),
(6,	3,	'2024',	2,	'1',	'2025-07-31 07:07:27.160638',	'2025-07-31 07:07:27.160638');

DROP TABLE IF EXISTS "attributes";
DROP SEQUENCE IF EXISTS attributes_id_seq;
CREATE SEQUENCE attributes_id_seq INCREMENT 1 MINVALUE 1 MAXVALUE 2147483647 CACHE 1;

CREATE TABLE "public"."attributes" (
    "id" integer DEFAULT nextval('attributes_id_seq') NOT NULL,
    "product_id" integer,
    "name" character varying(100) NOT NULL,
    "sort_order" integer DEFAULT '0',
    "is_active" boolean DEFAULT true,
    "created_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    "updated_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    CONSTRAINT "attributes_pkey" PRIMARY KEY ("id")
)
WITH (oids = false);

CREATE UNIQUE INDEX attributes_product_id_name_key ON public.attributes USING btree (product_id, name);

TRUNCATE "attributes";
INSERT INTO "attributes" ("id", "product_id", "name", "sort_order", "is_active", "created_at", "updated_at") VALUES
(1,	1,	'颜色',	1,	'1',	'2025-07-31 07:07:27.159918',	'2025-07-31 07:07:27.159918'),
(2,	1,	'版本',	2,	'1',	'2025-07-31 07:07:27.159918',	'2025-07-31 07:07:27.159918'),
(3,	1,	'年份',	3,	'1',	'2025-07-31 07:07:27.159918',	'2025-07-31 07:07:27.159918');

DROP TABLE IF EXISTS "categories";
DROP SEQUENCE IF EXISTS categories_id_seq;
CREATE SEQUENCE categories_id_seq INCREMENT 1 MINVALUE 1 MAXVALUE 2147483647 CACHE 1;

CREATE TABLE "public"."categories" (
    "id" integer DEFAULT nextval('categories_id_seq') NOT NULL,
    "name" character varying(100) NOT NULL,
    "is_active" boolean DEFAULT true,
    "created_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    "updated_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    CONSTRAINT "categories_pkey" PRIMARY KEY ("id")
)
WITH (oids = false);

TRUNCATE "categories";
INSERT INTO "categories" ("id", "name", "is_active", "created_at", "updated_at") VALUES
(1,	'玩具',	'1',	'2025-07-31 07:07:27.156785',	'2025-07-31 07:07:27.156785'),
(2,	'数码产品',	'1',	'2025-07-31 07:07:27.156785',	'2025-07-31 07:07:27.156785'),
(3,	'家居用品',	'1',	'2025-07-31 07:07:27.156785',	'2025-07-31 07:07:27.156785'),
(4,	'服装',	'1',	'2025-07-31 07:07:27.156785',	'2025-07-31 07:07:27.156785');

DROP TABLE IF EXISTS "coupon_membership_levels";
CREATE TABLE "public"."coupon_membership_levels" (
    "coupon_id" integer NOT NULL,
    "membership_level_id" integer NOT NULL,
    "created_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    "updated_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    CONSTRAINT "coupon_membership_levels_pkey" PRIMARY KEY ("coupon_id", "membership_level_id")
)
WITH (oids = false);

TRUNCATE "coupon_membership_levels";

DROP TABLE IF EXISTS "coupon_products";
CREATE TABLE "public"."coupon_products" (
    "coupon_id" integer NOT NULL,
    "product_id" integer NOT NULL,
    "created_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    "updated_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    CONSTRAINT "coupon_products_pkey" PRIMARY KEY ("coupon_id", "product_id")
)
WITH (oids = false);

TRUNCATE "coupon_products";

DROP TABLE IF EXISTS "coupons";
DROP SEQUENCE IF EXISTS coupons_id_seq;
CREATE SEQUENCE coupons_id_seq INCREMENT 1 MINVALUE 1 MAXVALUE 2147483647 CACHE 1;

CREATE TABLE "public"."coupons" (
    "id" integer DEFAULT nextval('coupons_id_seq') NOT NULL,
    "code" character varying(50) NOT NULL,
    "description" text,
    "discount_type" character varying(20) NOT NULL,
    "discount_value" numeric(10,2) NOT NULL,
    "minimum_order_amount" numeric(10,2) DEFAULT '0',
    "valid_from" timestamp NOT NULL,
    "valid_until" timestamp NOT NULL,
    "total_quantity" integer DEFAULT '0',
    "remaining_quantity" integer DEFAULT '0',
    "is_active" boolean DEFAULT true,
    "created_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    "updated_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    CONSTRAINT "coupons_pkey" PRIMARY KEY ("id"),
    CONSTRAINT "coupons_discount_type_check" CHECK (((discount_type)::text = ANY (ARRAY[('percentage'::character varying)::text, ('fixed'::character varying)::text])))
)
WITH (oids = false);

CREATE UNIQUE INDEX coupons_code_key ON public.coupons USING btree (code);

TRUNCATE "coupons";

DROP TABLE IF EXISTS "homepage";
DROP SEQUENCE IF EXISTS homepage_id_seq;
CREATE SEQUENCE homepage_id_seq INCREMENT 1 MINVALUE 1 MAXVALUE 2147483647 CACHE 1;

CREATE TABLE "public"."homepage" (
    "id" integer DEFAULT nextval('homepage_id_seq') NOT NULL,
    "is_active" boolean DEFAULT true,
    "config" jsonb NOT NULL,
    CONSTRAINT "homepage_pkey" PRIMARY KEY ("id")
)
WITH (oids = false);

TRUNCATE "homepage";
INSERT INTO "homepage" ("id", "is_active", "config") VALUES
(2,	'1',	'{"recommend": [{"id": 101, "name": "高效能空气净化器", "image_url": "https://dummyimage.com/600x400/000/fff", "description": "采用先进过滤技术，净化效果显著，适合家庭及办公场所。"}, {"id": 102, "name": "智能手环", "image_url": "https://dummyimage.com/600x400/000/fff", "description": "支持心率监测与运动追踪，时尚轻便，全天候佩戴舒适。"}, {"id": 103, "name": "无线蓝牙耳机", "image_url": "https://dummyimage.com/600x400/000/fff", "description": "高清音质，长续航，支持多设备连接。"}], "company_info": "我们是一家专注于高品质商品的公司，致力于为客户提供最优质的购物体验。"}');

DROP TABLE IF EXISTS "membership_levels";
DROP SEQUENCE IF EXISTS membership_levels_id_seq;
CREATE SEQUENCE membership_levels_id_seq INCREMENT 1 MINVALUE 1 MAXVALUE 2147483647 CACHE 1;

CREATE TABLE "public"."membership_levels" (
    "id" integer DEFAULT nextval('membership_levels_id_seq') NOT NULL,
    "name" character varying(50) NOT NULL,
    "description" text,
    "priority" integer DEFAULT '0',
    "created_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    "updated_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    CONSTRAINT "membership_levels_pkey" PRIMARY KEY ("id")
)
WITH (oids = false);

CREATE UNIQUE INDEX membership_levels_name_key ON public.membership_levels USING btree (name);

TRUNCATE "membership_levels";
INSERT INTO "membership_levels" ("id", "name", "description", "priority", "created_at", "updated_at") VALUES
(1,	'普通会员',	'默认会员等级',	1,	'2025-07-31 07:07:27.157607',	'2025-07-31 07:07:27.157607'),
(2,	'黄金会员',	'享受更高折扣和优先服务',	2,	'2025-07-31 07:07:27.157607',	'2025-07-31 07:07:27.157607'),
(3,	'钻石会员',	'尊贵会员，享受全部特权',	3,	'2025-07-31 07:07:27.157607',	'2025-07-31 07:07:27.157607');

DROP TABLE IF EXISTS "product_attribute_values";
CREATE TABLE "public"."product_attribute_values" (
    "product_id" integer NOT NULL,
    "attribute_value_id" integer NOT NULL,
    CONSTRAINT "product_attribute_values_pkey" PRIMARY KEY ("product_id", "attribute_value_id")
)
WITH (oids = false);

TRUNCATE "product_attribute_values";
INSERT INTO "product_attribute_values" ("product_id", "attribute_value_id") VALUES
(1,	1),
(1,	3),
(1,	5),
(2,	2),
(2,	4),
(2,	6),
(3,	1),
(3,	4),
(3,	5),
(4,	2),
(4,	3),
(4,	6);

DROP TABLE IF EXISTS "product_metadata";
DROP SEQUENCE IF EXISTS product_metadata_id_seq;
CREATE SEQUENCE product_metadata_id_seq INCREMENT 1 MINVALUE 1 MAXVALUE 2147483647 CACHE 1;

CREATE TABLE "public"."product_metadata" (
    "id" integer DEFAULT nextval('product_metadata_id_seq') NOT NULL,
    "product_id" integer,
    "specs" jsonb DEFAULT '{}',
    "images" jsonb DEFAULT '[]',
    "description" text,
    "member_benefits" jsonb DEFAULT '{}',
    "created_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    "updated_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    CONSTRAINT "product_metadata_pkey" PRIMARY KEY ("id")
)
WITH (oids = false);

TRUNCATE "product_metadata";
INSERT INTO "product_metadata" ("id", "product_id", "specs", "images", "description", "member_benefits", "created_at", "updated_at") VALUES
(4,	4,	'{"声音": "有", "轨道长度": "2米"}',	'["https://dummyimage.com/600x400/000/fff", "https://dummyimage.com/600x400/000/fff", "https://dummyimage.com/600x400/000/fff", "https://dummyimage.com/600x400/000/fff"]',	'电动火车描述',	'{}',	'2025-07-31 07:07:27.15923',	'2025-07-31 07:07:27.15923'),
(3,	3,	'{"件数": "120", "颜色": "多彩"}',	'["https://dummyimage.com/600x400/000/fff", "https://dummyimage.com/600x400/000/fff", "https://dummyimage.com/600x400/000/fff", "https://dummyimage.com/600x400/000/fff"]',	'积木套装描述',	'{"折扣": "5%"}',	'2025-07-31 07:07:27.15923',	'2025-07-31 07:07:27.15923'),
(2,	2,	'{"尺寸": "30cm", "材质": "棉"}',	'["https://dummyimage.com/600x400/000/fff", "https://dummyimage.com/600x400/000/fff", "https://dummyimage.com/600x400/000/fff", "https://dummyimage.com/600x400/000/fff"]',	'毛绒熊描述',	'{"包邮": true}',	'2025-07-31 07:07:27.15923',	'2025-07-31 07:07:27.15923'),
(1,	1,	'{"容量": "20Ah", "尺寸": "1200×500×980 mm", "材质": "铝合金", "电压": "48V", "电池": "锂电池", "重量": "18kg", "颜色": "红色", "保修期": "1年", "显示屏": "LCD液晶显示", "充电时间": "4-6小时", "刹车系统": "前后碟刹", "工作温度": "-10℃ 至 45℃", "控制方式": "智能控制器", "最大载重": "120kg", "电机功率": "500W", "续航里程": "60公里", "轮胎类型": "真空胎", "连接方式": "蓝牙+APP", "防水等级": "IP65"}',	'["https://dummyimage.com/600x400/000/fff", "https://dummyimage.com/600x400/000/fff", "https://dummyimage.com/600x400/000/fff", "https://dummyimage.com/600x400/000/fff"]',	'智能遥控车是一种集成了无线遥控、智能避障和路径规划等功能的高科技玩具或教学平台。它通常由电动驱动系统、主控芯片（如Arduino或树莓派）、传感器模块（如红外、超声波）和无线通信模块（如蓝牙、WiFi）组成，能够实现精准移动、自动避障、循迹行驶等操作。用户可通过遥控器、手机APP或语音进行控制，也可编程设定任务，实现智能化运行。广泛应用于编程教学、机器人竞赛及创客项目中，是学习人工智能和物联网技术的理想载体。',	'{"1": "无优惠", "2": "10%折扣", "3": "20%折扣"}',	'2025-07-31 07:07:27.15923',	'2025-07-31 07:07:27.15923');

DROP TABLE IF EXISTS "product_skus";
DROP SEQUENCE IF EXISTS product_skus_id_seq;
CREATE SEQUENCE product_skus_id_seq INCREMENT 1 MINVALUE 1 MAXVALUE 2147483647 CACHE 1;

CREATE TABLE "public"."product_skus" (
    "id" integer DEFAULT nextval('product_skus_id_seq') NOT NULL,
    "product_id" integer,
    "sku_code" character varying(100) NOT NULL,
    "price" numeric(10,2) NOT NULL,
    "stock" integer DEFAULT '0',
    "is_active" boolean DEFAULT true,
    "created_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    "updated_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    CONSTRAINT "product_skus_pkey" PRIMARY KEY ("id")
)
WITH (oids = false);

CREATE UNIQUE INDEX product_skus_sku_code_key ON public.product_skus USING btree (sku_code);

TRUNCATE "product_skus";
INSERT INTO "product_skus" ("id", "product_id", "sku_code", "price", "stock", "is_active", "created_at", "updated_at") VALUES
(1,	1,	'SKU001',	199.99,	50,	'1',	'2025-07-31 07:07:27.16225',	'2025-07-31 07:07:27.16225'),
(2,	1,	'SKU002',	209.99,	30,	'1',	'2025-07-31 07:07:27.16225',	'2025-07-31 07:07:27.16225'),
(3,	2,	'SKU003',	89.99,	100,	'1',	'2025-07-31 07:07:27.16225',	'2025-07-31 07:07:27.16225'),
(4,	3,	'SKU004',	129.00,	20,	'1',	'2025-07-31 07:07:27.16225',	'2025-07-31 07:07:27.16225'),
(5,	4,	'SKU005',	159.50,	15,	'1',	'2025-07-31 07:07:27.16225',	'2025-07-31 07:07:27.16225');

DROP TABLE IF EXISTS "products";
DROP SEQUENCE IF EXISTS products_id_seq;
CREATE SEQUENCE products_id_seq INCREMENT 1 MINVALUE 1 MAXVALUE 2147483647 CACHE 1;

CREATE TABLE "public"."products" (
    "id" integer DEFAULT nextval('products_id_seq') NOT NULL,
    "name" character varying(255) NOT NULL,
    "description" text,
    "category_id" integer,
    "base_price" numeric(10,2) NOT NULL,
    "is_active" boolean DEFAULT true,
    "created_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    "updated_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    CONSTRAINT "products_pkey" PRIMARY KEY ("id")
)
WITH (oids = false);

TRUNCATE "products";
INSERT INTO "products" ("id", "name", "description", "category_id", "base_price", "is_active", "created_at", "updated_at") VALUES
(1,	'智能遥控车',	'可遥控操作的玩具车',	1,	199.99,	'1',	'2025-07-31 07:07:27.158403',	'2025-07-31 07:07:27.158403'),
(2,	'毛绒熊',	'柔软的毛绒玩具熊',	1,	89.99,	'1',	'2025-07-31 07:07:27.158403',	'2025-07-31 07:07:27.158403'),
(3,	'积木套装',	'启发孩子想象力的积木套装',	1,	129.00,	'1',	'2025-07-31 07:07:27.158403',	'2025-07-31 07:07:27.158403'),
(4,	'电动火车',	'仿真电动火车模型',	1,	159.50,	'1',	'2025-07-31 07:07:27.158403',	'2025-07-31 07:07:27.158403');

DROP TABLE IF EXISTS "sku_attribute_values";
CREATE TABLE "public"."sku_attribute_values" (
    "sku_id" integer NOT NULL,
    "attribute_value_id" integer NOT NULL,
    CONSTRAINT "sku_attribute_values_pkey" PRIMARY KEY ("sku_id", "attribute_value_id")
)
WITH (oids = false);

TRUNCATE "sku_attribute_values";
INSERT INTO "sku_attribute_values" ("sku_id", "attribute_value_id") VALUES
(1,	1),
(1,	3),
(1,	5),
(2,	1),
(2,	4),
(2,	6),
(3,	2),
(3,	3),
(3,	5),
(4,	1),
(4,	4),
(4,	5),
(5,	2),
(5,	3),
(5,	6);

DROP TABLE IF EXISTS "user_coupons";
DROP SEQUENCE IF EXISTS user_coupons_id_seq;
CREATE SEQUENCE user_coupons_id_seq INCREMENT 1 MINVALUE 1 MAXVALUE 2147483647 CACHE 1;

CREATE TABLE "public"."user_coupons" (
    "id" integer DEFAULT nextval('user_coupons_id_seq') NOT NULL,
    "user_id" integer,
    "coupon_id" integer,
    "status" character varying(20) DEFAULT 'issued',
    "issued_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    "used_at" timestamp,
    "expired_at" timestamp,
    "created_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    "updated_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    CONSTRAINT "user_coupons_pkey" PRIMARY KEY ("id")
)
WITH (oids = false);

TRUNCATE "user_coupons";

DROP TABLE IF EXISTS "users";
DROP SEQUENCE IF EXISTS users_id_seq;
CREATE SEQUENCE users_id_seq INCREMENT 1 MINVALUE 1 MAXVALUE 2147483647 CACHE 1;

CREATE TABLE "public"."users" (
    "id" integer DEFAULT nextval('users_id_seq') NOT NULL,
    "phone_number" character varying(20) NOT NULL,
    "username" character varying(50) NOT NULL,
    "membership_level_id" integer DEFAULT '1',
    "is_active" boolean DEFAULT true,
    "created_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    "updated_at" timestamp DEFAULT CURRENT_TIMESTAMP NOT NULL,
    CONSTRAINT "users_pkey" PRIMARY KEY ("id")
)
WITH (oids = false);

CREATE UNIQUE INDEX users_phone_number_key ON public.users USING btree (phone_number);

CREATE UNIQUE INDEX users_username_key ON public.users USING btree (username);

TRUNCATE "users";
INSERT INTO "users" ("id", "phone_number", "username", "membership_level_id", "is_active", "created_at", "updated_at") VALUES
(1,	'18061809405',	'jorakuten',	1,	'1',	'2025-07-31 07:28:12.04595',	'2025-07-31 07:28:12.04595');

ALTER TABLE ONLY "public"."attribute_values" ADD CONSTRAINT "attribute_values_attribute_id_fkey" FOREIGN KEY (attribute_id) REFERENCES attributes(id) ON DELETE CASCADE NOT DEFERRABLE;

ALTER TABLE ONLY "public"."attributes" ADD CONSTRAINT "attributes_product_id_fkey" FOREIGN KEY (product_id) REFERENCES products(id) ON DELETE CASCADE NOT DEFERRABLE;

ALTER TABLE ONLY "public"."coupon_membership_levels" ADD CONSTRAINT "coupon_membership_levels_coupon_id_fkey" FOREIGN KEY (coupon_id) REFERENCES coupons(id) ON DELETE CASCADE NOT DEFERRABLE;
ALTER TABLE ONLY "public"."coupon_membership_levels" ADD CONSTRAINT "coupon_membership_levels_membership_level_id_fkey" FOREIGN KEY (membership_level_id) REFERENCES membership_levels(id) ON DELETE CASCADE NOT DEFERRABLE;

ALTER TABLE ONLY "public"."coupon_products" ADD CONSTRAINT "coupon_products_coupon_id_fkey" FOREIGN KEY (coupon_id) REFERENCES coupons(id) ON DELETE CASCADE NOT DEFERRABLE;
ALTER TABLE ONLY "public"."coupon_products" ADD CONSTRAINT "coupon_products_product_id_fkey" FOREIGN KEY (product_id) REFERENCES products(id) ON DELETE CASCADE NOT DEFERRABLE;

ALTER TABLE ONLY "public"."product_attribute_values" ADD CONSTRAINT "product_attribute_values_attribute_value_id_fkey" FOREIGN KEY (attribute_value_id) REFERENCES attribute_values(id) ON DELETE CASCADE NOT DEFERRABLE;
ALTER TABLE ONLY "public"."product_attribute_values" ADD CONSTRAINT "product_attribute_values_product_id_fkey" FOREIGN KEY (product_id) REFERENCES products(id) ON DELETE CASCADE NOT DEFERRABLE;

ALTER TABLE ONLY "public"."product_metadata" ADD CONSTRAINT "product_metadata_product_id_fkey" FOREIGN KEY (product_id) REFERENCES products(id) ON DELETE CASCADE NOT DEFERRABLE;

ALTER TABLE ONLY "public"."product_skus" ADD CONSTRAINT "product_skus_product_id_fkey" FOREIGN KEY (product_id) REFERENCES products(id) ON DELETE CASCADE NOT DEFERRABLE;

ALTER TABLE ONLY "public"."products" ADD CONSTRAINT "products_category_id_fkey" FOREIGN KEY (category_id) REFERENCES categories(id) ON DELETE SET NULL NOT DEFERRABLE;

ALTER TABLE ONLY "public"."sku_attribute_values" ADD CONSTRAINT "sku_attribute_values_attribute_value_id_fkey" FOREIGN KEY (attribute_value_id) REFERENCES attribute_values(id) ON DELETE CASCADE NOT DEFERRABLE;
ALTER TABLE ONLY "public"."sku_attribute_values" ADD CONSTRAINT "sku_attribute_values_sku_id_fkey" FOREIGN KEY (sku_id) REFERENCES product_skus(id) ON DELETE CASCADE NOT DEFERRABLE;

ALTER TABLE ONLY "public"."user_coupons" ADD CONSTRAINT "user_coupons_coupon_id_fkey" FOREIGN KEY (coupon_id) REFERENCES coupons(id) ON DELETE CASCADE NOT DEFERRABLE;
ALTER TABLE ONLY "public"."user_coupons" ADD CONSTRAINT "user_coupons_user_id_fkey" FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE NOT DEFERRABLE;

ALTER TABLE ONLY "public"."users" ADD CONSTRAINT "users_membership_level_id_fkey" FOREIGN KEY (membership_level_id) REFERENCES membership_levels(id) ON DELETE SET NULL NOT DEFERRABLE;

-- 2025-08-01 06:44:33 UTC

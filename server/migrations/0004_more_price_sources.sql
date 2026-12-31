INSERT INTO sources (name, topic, url) VALUES
    ('Mandi Bhav India', 'prices', 'https://www.mandibhavindia.in/en/commodities'),
    ('Vegetable Market Price', 'prices', 'https://vegetablemarketprice.com/')
ON CONFLICT (url) DO NOTHING;

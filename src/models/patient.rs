use std::fmt;

#[derive(Debug, Clone)]
pub struct Patient {
    pub patient_id: String,
    pub name: String,
    pub age: i64,
    pub gender: String,
    pub height: f64,
    pub weight: f64,
    pub blood_pressure: String,
    pub blood_sugar: f64,
    pub cholesterol: f64,
    pub check_date: String,
}

impl Patient {
    pub fn new(
        patient_id: String,
        name: String,
        age: i64,
        gender: String,
        height: f64,
        weight: f64,
        blood_pressure: String,
        blood_sugar: f64,
        cholesterol: f64,
        check_date: String,
    ) -> Self {
        Self {
            patient_id, name, age, gender, height, weight,
            blood_pressure, blood_sugar, cholesterol, check_date,
        }
    }

    /// 验证患者数据，成功返回 Ok(())，失败返回具体错误信息。
    pub fn validate(&self) -> Result<(), String> {
        if self.patient_id.trim().is_empty() {
            return Err("患者ID不能为空".into());
        }
        if !self.patient_id.starts_with('P') {
            return Err("患者ID必须以'P'开头".into());
        }
        if self.name.trim().is_empty() {
            return Err("姓名不能为空".into());
        }
        if !(0..=120).contains(&self.age) {
            return Err("年龄必须在0-120之间".into());
        }

        let g = self.gender.trim();
        if !["男", "女", "M", "F", "m", "f"].contains(&g) {
            return Err("性别必须是'男'、'女'、'M'或'F'".into());
        }
        if !(50.0..=250.0).contains(&self.height) {
            return Err("身高必须在50-250cm之间".into());
        }
        if !(20.0..=200.0).contains(&self.weight) {
            return Err("体重必须在20-200kg之间".into());
        }

        // 血压：收缩压/舒张压
        let bp = self.blood_pressure.trim();
        let parts: Vec<&str> = bp.split('/').collect();
        if parts.len() != 2 {
            return Err("血压格式必须为'收缩压/舒张压'，例如120/80".into());
        }
        let sys: i32 = parts[0].trim().parse()
            .map_err(|_| "血压格式无效".to_string())?;
        let dia: i32 = parts[1].trim().parse()
            .map_err(|_| "血压格式无效".to_string())?;
        if !(50..=300).contains(&sys) || !(30..=200).contains(&dia) {
            return Err("血压数值超出合理范围".into());
        }
        if sys <= dia {
            return Err("收缩压必须大于舒张压".into());
        }

        if !(0.0..=50.0).contains(&self.blood_sugar) {
            return Err("血糖数值超出合理范围".into());
        }
        if !(0.0..=20.0).contains(&self.cholesterol) {
            return Err("胆固醇数值超出合理范围".into());
        }

        validate_date(&self.check_date)?;
        Ok(())
    }

    /// 序列化为制表符分隔的一行（对应 Python 的 to_string）。
    pub fn to_string(&self) -> String {
        format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            self.patient_id,
            self.name,
            self.age,
            self.gender,
            self.height,
            self.weight,
            self.blood_pressure,
            self.blood_sugar,
            self.cholesterol,
            self.check_date,
        )
    }
}

impl fmt::Display for Patient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "患者ID: {}\n姓名: {}\n年龄: {}\n性别: {}\n身高: {} cm\n体重: {} kg\n血压: {}\n血糖: {}\n胆固醇: {}\n检查日期: {}",
            self.patient_id, self.name, self.age, self.gender,
            self.height, self.weight, self.blood_pressure,
            self.blood_sugar, self.cholesterol, self.check_date
        )
    }
}

fn validate_date(date: &str) -> Result<(), String> {
    let s = date.trim();
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() != 3 || parts[0].len() != 4
        || parts[1].len() != 2 || parts[2].len() != 2
    {
        return Err("检查日期格式必须为YYYY-MM-DD".into());
    }
    let year: i32 = parts[0].parse().map_err(|_| "检查日期格式必须为YYYY-MM-DD".to_string())?;
    let month: u32 = parts[1].parse().map_err(|_| "检查日期格式必须为YYYY-MM-DD".to_string())?;
    let day: u32 = parts[2].parse().map_err(|_| "检查日期格式必须为YYYY-MM-DD".to_string())?;

    if !(1..=12).contains(&month) {
        return Err("检查日期月份无效".into());
    }
    let leap = (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0);
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => if leap { 29 } else { 28 },
        _ => 0,
    };
    if !(1..=max_day).contains(&day) {
        return Err("检查日期天数无效".into());
    }
    Ok(())
}
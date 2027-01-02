//! Today's program guide for a live channel.（中文说明：通道）
//!
//! The official EPG endpoint returns protobuf with only a handful of fields;（中文说明：返回）
//! parsing it here avoids adding a protobuf runtime dependency.（中文说明）

use serde::Serialize; // 引入模块 serde::Serialize
use std::io::Read; // 引入模块 std::io::Read
use std::time::{Duration, SystemTime, UNIX_EPOCH}; // 引入模块 std::time::

const EPG_BASE: &str = "https://capi.yangshipin.cn/api/yspepg/program/"; // 定义常量 EPG_BASE
const EPG_TIMEOUT: Duration = Duration::from_secs(8); // 定义常量 EPG_TIMEOUT
const MAX_EPG_BYTES: u64 = 2 * 1024 * 1024; // 定义常量 MAX_EPG_BYTES
const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
    AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36"; // 执行语句

#[derive(Clone, Debug, PartialEq, Eq, Serialize)] // 派生常用特征实现
pub struct EpgProgram { // 定义结构体 EpgProgram
    pub title: String, // 字段/参数 title
    #[serde(rename = "start")] // 序列化/反序列化属性
    pub start_time: i64, // 字段/参数 start_time
    #[serde(rename = "end")] // 序列化/反序列化属性
    pub end_time: i64, // 字段/参数 end_time
    #[serde(rename = "startLabel")] // 序列化/反序列化属性
    pub start_label: String, // 字段/参数 start_label
    #[serde(rename = "endLabel")] // 序列化/反序列化属性
    pub end_label: String, // 字段/参数 end_label
} // 结束代码块

pub fn today_key() -> String { // 定义公开函数 today_key
    let (year, month, day) = shanghai_date(); // 解构绑定变量
    format!("{year:04}{month:02}{day:02}") // 格式化字符串
} // 结束代码块

pub fn today_label() -> String { // 定义公开函数 today_label
    let (_, month, day) = shanghai_date(); // 解构绑定变量
    let days = (now_secs() + 8 * 3600).div_euclid(86_400); // 绑定变量 days
    let weekday = match (days + 4).rem_euclid(7) { // 绑定变量 weekday
        0 => "周日", // 匹配分支处理
        1 => "周一", // 匹配分支处理
        2 => "周二", // 匹配分支处理
        3 => "周三", // 匹配分支处理
        4 => "周四", // 匹配分支处理
        5 => "周五", // 匹配分支处理
        _ => "周六", // 匹配分支处理
    }; // 结束代码块
    format!("{month}月{day}日 {weekday}") // 格式化字符串
} // 结束代码块

pub fn fetch_today(pid: &str) -> Result<Vec<EpgProgram>, String> { // 定义公开函数 fetch_today
    if pid.starts_with("gdtv-") {
        return Ok(Vec::new());
    }
    let date = today_key(); // 绑定变量 date
    if let Some(live_id) = pid.strip_prefix("fengshows-") {
        let valid_id = (8..=64).contains(&live_id.len())
            && live_id
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() || byte == b'-');
        if !valid_id {
            return Err("凤凰秀频道 ID 无效".to_string());
        }
        let url = format!(
            "https://api.fengshows.cn/live/{live_id}/resources?dir=asc&date={date}&page=1&page_size=99"
        );
        let agent = ureq::AgentBuilder::new().timeout(EPG_TIMEOUT).build();
        let response = agent
            .get(&url)
            .set("Referer", "https://www.fengshows.com/")
            .set("User-Agent", USER_AGENT)
            .set("Accept", "application/json")
            .call()
            .map_err(|error| format!("凤凰秀节目单请求失败：{error}"))?;
        let mut bytes = Vec::new();
        response
            .into_reader()
            .take(MAX_EPG_BYTES)
            .read_to_end(&mut bytes)
            .map_err(|error| format!("读取凤凰秀节目单响应失败：{error}"))?;
        return parse_fengshows_programs(&bytes);
    }
    let url = program_url(pid, &date)?; // 绑定变量 url
    let agent = ureq::AgentBuilder::new().timeout(EPG_TIMEOUT).build(); // 绑定变量 agent
    let response = agent // 绑定变量 response
        .get(&url) // 调用方法 get
        .set("Referer", "https://yangshipin.cn/") // 调用方法 set
        .set("User-Agent", USER_AGENT) // 调用方法 set
        .set("Accept", "application/octet-stream") // 调用方法 set
        .call() // 调用方法 call
        .map_err(|error| format!("节目单请求失败：{error}"))?; // 错误处理与转换

    let mut bytes = Vec::new(); // 声明可变变量 bytes
    response // 执行语句
        .into_reader() // 调用方法 into_reader
        .take(MAX_EPG_BYTES) // 调用方法 take
        .read_to_end(&mut bytes) // 调用方法 read_to_end
        .map_err(|error| format!("读取节目单响应失败：{error}"))?; // 错误处理与转换
    parse_programs(&bytes) // 调用 parse_programs
} // 结束代码块

pub fn parse_fengshows_programs(bytes: &[u8]) -> Result<Vec<EpgProgram>, String> {
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|error| format!("解析凤凰秀节目单 JSON 失败：{error}"))?;
    let Some(items) = value.as_array() else {
        return Ok(Vec::new());
    };
    let mut entries = Vec::new();
    for item in items {
        let Some(title) = item.get("title").and_then(serde_json::Value::as_str) else {
            continue;
        };
        let title = title.trim();
        if title.is_empty() {
            continue;
        }
        let Some(event_time) = item.get("event_time").and_then(serde_json::Value::as_str) else {
            continue;
        };
        let Some(start_time) = parse_iso8601_utc(event_time) else {
            continue;
        };
        entries.push((start_time, title.to_string()));
    }
    entries.sort_by_key(|(start, _)| *start);
    let mut programs = Vec::with_capacity(entries.len());
    for i in 0..entries.len() {
        let (start_time, ref title) = entries[i];
        let end_time = entries
            .get(i + 1)
            .map(|(next_start, _)| (*next_start).max(start_time + 60))
            .unwrap_or_else(|| {
                let day_start = (start_time + 8 * 3600).div_euclid(86_400) * 86_400 - 8 * 3600;
                let day_end = day_start + 86_400 - 1;
                (start_time + 3600).min(day_end).max(start_time + 60)
            });
        programs.push(EpgProgram {
            title: title.clone(),
            start_time,
            end_time,
            start_label: format_hhmm(start_time),
            end_label: format_hhmm(end_time),
        });
    }
    Ok(programs)
}

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = year - i64::from(month <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m = month as u64;
    let d = day as u64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe as i64 - 719_468
}

fn parse_iso8601_utc(input: &str) -> Option<i64> {
    let s = input.trim();
    if s.len() < 19 {
        return None;
    }
    let bytes = s.as_bytes();
    if bytes[4] != b'-' || bytes[7] != b'-' || (bytes[10] != b'T' && bytes[10] != b' ') {
        return None;
    }
    if bytes[13] != b':' || bytes[16] != b':' {
        return None;
    }
    let year: i64 = s[0..4].parse().ok()?;
    let month: u32 = s[5..7].parse().ok()?;
    let day: u32 = s[8..10].parse().ok()?;
    let hour: i64 = s[11..13].parse().ok()?;
    let min: i64 = s[14..16].parse().ok()?;
    let sec: i64 = s[17..19].parse().ok()?;
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || !(0..=23).contains(&hour)
        || !(0..=59).contains(&min)
        || !(0..=59).contains(&sec)
    {
        return None;
    }
    Some(days_from_civil(year, month, day) * 86_400 + hour * 3600 + min * 60 + sec)
}

pub fn now_secs() -> i64 { // 定义公开函数 now_secs
    SystemTime::now() // 执行语句
        .duration_since(UNIX_EPOCH) // 调用方法 duration_since
        .map(|duration| duration.as_secs() as i64) // 映射转换值
        .unwrap_or_default() // 调用方法 unwrap_or_default
} // 结束代码块

pub fn program_url(pid: &str, date_yyyymmdd: &str) -> Result<String, String> { // 定义公开函数 program_url
    if pid.is_empty() || pid.len() > 32 || !pid.bytes().all(|byte| byte.is_ascii_digit()) { // 条件判断
        return Err("频道 PID 无效".to_string()); // 返回结果
    } // 结束代码块
    let valid_date = date_yyyymmdd.len() == 8 // 绑定变量 valid_date
        && date_yyyymmdd.bytes().all(|byte| byte.is_ascii_digit()) // 执行语句
        && date_yyyymmdd[4..6] // 执行语句
            .parse::<u32>() // 调用方法 parse
            .is_ok_and(|month| (1..=12).contains(&month)) // 调用方法 is_ok_and
        && date_yyyymmdd[6..8] // 执行语句
            .parse::<u32>() // 调用方法 parse
            .is_ok_and(|day| (1..=31).contains(&day)); // 调用方法 is_ok_and
    if !valid_date { // 条件判断
        return Err("节目单日期无效".to_string()); // 返回结果
    } // 结束代码块
    Ok(format!("{EPG_BASE}{pid}/{date_yyyymmdd}")) // 返回成功结果
} // 结束代码块

fn shanghai_date() -> (i32, u32, u32) { // 定义函数 shanghai_date
    let days = (now_secs() + 8 * 3600).div_euclid(86_400); // 绑定变量 days
    civil_from_days(days) // 调用 civil_from_days
} // 结束代码块

fn civil_from_days(days: i64) -> (i32, u32, u32) { // 定义函数 civil_from_days
    let z = days + 719_468; // 绑定变量 z
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097; // 绑定变量 era
    let doe = (z - era * 146_097) as u64; // 绑定变量 doe
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365; // 绑定变量 yoe
    let mut year = yoe as i64 + era * 400; // 声明可变变量 year
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // 绑定变量 doy
    let mp = (5 * doy + 2) / 153; // 绑定变量 mp
    let day = doy - (153 * mp + 2) / 5 + 1; // 绑定变量 day
    let month = if mp < 10 { mp + 3 } else { mp - 9 }; // 绑定变量 month
    if month <= 2 { // 条件判断
        year += 1; // 执行语句
    } // 结束代码块
    (year as i32, month as u32, day as u32) // 执行语句
} // 结束代码块

fn format_hhmm(timestamp: i64) -> String { // 定义函数 format_hhmm
    let seconds = (timestamp + 8 * 3600).rem_euclid(86_400); // 绑定变量 seconds
    format!("{:02}:{:02}", seconds / 3600, seconds % 3600 / 60) // 格式化字符串
} // 结束代码块

fn parse_programs(bytes: &[u8]) -> Result<Vec<EpgProgram>, String> { // 定义函数 parse_programs
    let mut reader = ProtoReader::new(bytes); // 声明可变变量 reader
    let mut programs = Vec::new(); // 声明可变变量 programs
    while reader.has_more() { // 条件循环
        let key = reader.read_varint()?; // 绑定变量 key
        let tag = key >> 3; // 绑定变量 tag
        let wire = (key & 0x07) as u8; // 绑定变量 wire
        if tag == 2 && wire == 2 { // 条件判断
            let payload = reader.read_bytes()?; // 绑定变量 payload
            if let Ok(Some(program)) = parse_program(payload) { // 模式匹配条件分支
                programs.push(program); // 执行语句
            } // 结束代码块
        } else { // 否则分支
            reader.skip(wire)?; // 错误向上传播
        } // 结束代码块
    } // 结束代码块
    programs.sort_by_key(|program| program.start_time); // 执行语句
    Ok(programs) // 返回成功结果
} // 结束代码块

fn parse_program(bytes: &[u8]) -> Result<Option<EpgProgram>, String> { // 定义函数 parse_program
    let mut reader = ProtoReader::new(bytes); // 声明可变变量 reader
    let mut title = String::new(); // 声明可变变量 title
    let mut start_time = 0i64; // 声明可变变量 start_time
    let mut end_time = 0i64; // 声明可变变量 end_time
    let mut start_label = String::new(); // 声明可变变量 start_label
    let mut end_label = String::new(); // 声明可变变量 end_label

    while reader.has_more() { // 条件循环
        let key = reader.read_varint()?; // 绑定变量 key
        let tag = key >> 3; // 绑定变量 tag
        let wire = (key & 0x07) as u8; // 绑定变量 wire
        match (tag, wire) { // 模式匹配分支
            (2, 2) => title = reader.read_string()?, // 匹配分支处理
            (3, 0) => start_time = reader.read_varint()? as i64, // 匹配分支处理
            (4, 0) => end_time = reader.read_varint()? as i64, // 匹配分支处理
            (5, 2) => start_label = reader.read_string()?, // 匹配分支处理
            (6, 2) => end_label = reader.read_string()?, // 匹配分支处理
            _ => reader.skip(wire)?, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    if title.trim().is_empty() || start_time <= 0 || end_time <= start_time { // 条件判断
        return Ok(None); // 返回结果
    } // 结束代码块
    if start_label.trim().is_empty() { // 条件判断
        start_label = format_hhmm(start_time); // 赋值 start_label
    } // 结束代码块
    if end_label.trim().is_empty() { // 条件判断
        end_label = format_hhmm(end_time); // 赋值 end_label
    } // 结束代码块
    Ok(Some(EpgProgram { // 返回成功结果
        title, // 传入或列举 title
        start_time, // 传入或列举 start_time
        end_time, // 传入或列举 end_time
        start_label, // 传入或列举 start_label
        end_label, // 传入或列举 end_label
    })) // 执行语句
} // 结束代码块

struct ProtoReader<'a> { // 定义结构体 ProtoReader
    data: &'a [u8], // 字段/参数 data
    position: usize, // 字段/参数 position
} // 结束代码块

impl<'a> ProtoReader<'a> { // 实现方法或特征
    fn new(data: &'a [u8]) -> Self { // 定义函数 new
        Self { data, position: 0 } // 构造或分支 Self
    } // 结束代码块

    fn has_more(&self) -> bool { // 定义函数 has_more
        self.position < self.data.len() // 执行语句
    } // 结束代码块

    fn read_varint(&mut self) -> Result<u64, String> { // 定义函数 read_varint
        let mut result = 0u64; // 声明可变变量 result
        let mut shift = 0u32; // 声明可变变量 shift
        while shift < 64 { // 条件循环
            let byte = *self // 绑定变量 byte
                .data // 调用方法 data
                .get(self.position) // 调用方法 get
                .ok_or_else(|| "节目单 protobuf 数据不完整".to_string())?; // 错误处理与转换
            self.position += 1; // 执行语句
            result |= u64::from(byte & 0x7f) << shift; // 执行语句
            if byte & 0x80 == 0 { // 条件判断
                return Ok(result); // 返回结果
            } // 结束代码块
            shift += 7; // 执行语句
        } // 结束代码块
        Err("节目单 protobuf varint 过长".to_string()) // 返回错误结果
    } // 结束代码块

    fn read_bytes(&mut self) -> Result<&'a [u8], String> { // 定义函数 read_bytes
        let length = self.read_varint()? as usize; // 绑定变量 length
        let end = self // 绑定变量 end
            .position // 调用方法 position
            .checked_add(length) // 调用方法 checked_add
            .filter(|end| *end <= self.data.len()) // 按条件过滤
            .ok_or_else(|| "节目单 protobuf 长度无效".to_string())?; // 错误处理与转换
        let bytes = &self.data[self.position..end]; // 绑定变量 bytes
        self.position = end; // 赋值 self.position
        Ok(bytes) // 返回成功结果
    } // 结束代码块

    fn read_string(&mut self) -> Result<String, String> { // 定义函数 read_string
        Ok(String::from_utf8_lossy(self.read_bytes()?).into_owned()) // 返回成功结果
    } // 结束代码块

    fn skip(&mut self, wire: u8) -> Result<(), String> { // 定义函数 skip
        match wire { // 模式匹配分支
            0 => { // 匹配分支处理
                self.read_varint()?; // 调用 read_varint
            } // 结束代码块
            1 => self.advance(8)?, // 匹配分支处理
            2 => { // 匹配分支处理
                let length = self.read_varint()? as usize; // 绑定变量 length
                self.advance(length)?; // 调用 advance
            } // 结束代码块
            5 => self.advance(4)?, // 匹配分支处理
            other => return Err(format!("不支持的节目单 protobuf 字段类型：{other}")), // 匹配分支处理
        } // 结束代码块
        Ok(()) // 返回成功结果
    } // 结束代码块

    fn advance(&mut self, length: usize) -> Result<(), String> { // 定义函数 advance
        self.position = self // 赋值 self.position
            .position // 调用方法 position
            .checked_add(length) // 调用方法 checked_add
            .filter(|end| *end <= self.data.len()) // 按条件过滤
            .ok_or_else(|| "节目单 protobuf 跳转越界".to_string())?; // 错误处理与转换
        Ok(()) // 返回成功结果
    } // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    fn varint(mut value: u64) -> Vec<u8> { // 定义函数 varint
        let mut bytes = Vec::new(); // 声明可变变量 bytes
        loop { // 持续循环
            let mut byte = (value & 0x7f) as u8; // 声明可变变量 byte
            value >>= 7; // 执行语句
            if value != 0 { // 条件判断
                byte |= 0x80; // 执行语句
            } // 结束代码块
            bytes.push(byte); // 执行语句
            if value == 0 { // 条件判断
                return bytes; // 返回结果
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    fn field_varint(tag: u64, value: u64) -> Vec<u8> { // 定义函数 field_varint
        let mut bytes = varint(tag << 3); // 声明可变变量 bytes
        bytes.extend(varint(value)); // 执行语句
        bytes // 执行语句
    } // 结束代码块

    fn field_string(tag: u64, value: &str) -> Vec<u8> { // 定义函数 field_string
        let mut bytes = varint((tag << 3) | 2); // 声明可变变量 bytes
        bytes.extend(varint(value.len() as u64)); // 执行语句
        bytes.extend_from_slice(value.as_bytes()); // 执行语句
        bytes // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn builds_epg_url() { // 定义函数 builds_epg_url
        assert_eq!( // 断言校验结果
            program_url("600152137", "20261129").unwrap(), // 调用 program_url
            "https://capi.yangshipin.cn/api/yspepg/program/600152137/20261129" // 执行语句
        ); // 执行语句
        assert!(program_url("abc", "20261129").is_err()); // 断言校验结果
        assert!(program_url("600152137", "2026-11-29").is_err()); // 断言校验结果
        assert!(program_url("600152137", "20261329").is_err()); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn parses_epg_protobuf() { // 定义函数 parses_epg_protobuf
        let mut program = Vec::new(); // 声明可变变量 program
        program.extend(field_string(1, "p1")); // 执行语句
        program.extend(field_string(2, "新闻联播")); // 执行语句
        program.extend(field_varint(3, 1_800_000_000)); // 执行语句
        program.extend(field_varint(4, 1_800_001_800)); // 执行语句
        program.extend(field_string(5, "19:00")); // 执行语句
        program.extend(field_string(6, "19:30")); // 执行语句
        let mut outer = varint((2 << 3) | 2); // 声明可变变量 outer
        outer.extend(varint(program.len() as u64)); // 执行语句
        outer.extend(program); // 执行语句

        let programs = parse_programs(&outer).unwrap(); // 绑定变量 programs
        assert_eq!(programs.len(), 1); // 断言校验结果
        assert_eq!(programs[0].title, "新闻联播"); // 断言校验结果
        assert_eq!(programs[0].start_label, "19:00"); // 断言校验结果
        assert_eq!(programs[0].end_label, "19:30"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn date_label_has_month_and_day() { // 定义函数 date_label_has_month_and_day
        let label = today_label(); // 绑定变量 label
        assert!(label.contains('月')); // 断言校验结果
        assert!(label.contains('日')); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn parses_fengshows_json_epg() {
        let json = br#"[
            {"title":"A","event_time":"2027-01-01T16:00:00.000Z"},
            {"title":"B","event_time":"2027-01-01T16:57:00.000Z"}
        ]"#;
        let programs = parse_fengshows_programs(json).unwrap();
        assert_eq!(programs.len(), 2);
        assert_eq!(programs[0].title, "A");
        assert_eq!(programs[0].start_label, "00:00");
        assert_eq!(programs[0].end_label, "00:57");
        assert_eq!(programs[1].start_label, "00:57");
        assert_eq!(programs[1].end_label, "01:57");
    }
} // 结束代码块
